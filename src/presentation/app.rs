use color_eyre::eyre::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout, Rect},
    style::Stylize,
    widgets::{Block, StatefulWidget, Widget},
};
use std::{sync::Arc, time::Duration};
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::{
    application::services::memory_service::MemoryService,
    domain::models::{
        agent::NannaiAgent,
        chat::Chat,
        message::{Message, MessageRole},
        page::{Page, total_pages},
    },
    presentation::{
        components::{
            chat_header::ChatHeader,
            chat_history::ChatHistory,
            chat_list::{ChatList, truncate},
            message_input::MessageInput,
            modal::{MAX_CHAT_TITLE, ModalView},
            outline::Outline,
        },
        state::{
            app_state::{AppState, ChatEntry, Focus, MessagePaging, Modal},
            chat_list_state::CHAT_PAGE_SIZE,
        },
        theme::color_scheme::ColorScheme,
    },
};

const MESSAGE_PAGE_SIZE: usize = 20;
const NOTICE_TTL: Duration = Duration::from_secs(4);
const DEFAULT_CHAT_TITLE: &str = "New chat";
const SIDEBAR_WIDTH: u16 = 34;
/// Below this width only the focused pane is shown.
const MIN_SPLIT_WIDTH: u16 = 80;

/// Which item to select after a chat page arrives.
#[derive(Clone, Copy)]
enum Selection {
    Keep,
    First,
    Last,
    Id(Uuid),
}

/// Results of background work, delivered back to the UI loop.
enum AppEvent {
    ChatsLoaded {
        result: Result<Page<Chat>, String>,
        selection: Selection,
        open_first: bool,
    },
    MessagesLoaded {
        chat_id: Uuid,
        result: Result<Page<Message>, String>,
        prepend: bool,
    },
    ChatCreated {
        result: Result<Chat, String>,
        first_message: Option<String>,
    },
    ChatDeleted {
        result: Result<Uuid, String>,
    },
    Reply {
        chat_id: Uuid,
        entry: ChatEntry,
    },
}

struct Ctx {
    agent: Arc<NannaiAgent>,
    memory: Arc<MemoryService>,
    sender: mpsc::UnboundedSender<AppEvent>,
}

impl Ctx {
    fn load_chats(&self, state: &mut AppState, page: usize, selection: Selection, open_first: bool) {
        state.chat_list.loading = true;
        let memory = self.memory.clone();
        let sender = self.sender.clone();
        tokio::spawn(async move {
            let result = memory
                .load_chats(page.max(1), CHAT_PAGE_SIZE)
                .await
                .map_err(|e| e.to_string());
            let _ = sender.send(AppEvent::ChatsLoaded {
                result,
                selection,
                open_first,
            });
        });
    }

    /// Make `chat` the active one and load its newest page of messages.
    fn open_chat(&self, state: &mut AppState, chat: Chat) {
        let chat_id = chat.id;
        state.active_chat = Some(chat);
        state.entries.clear();
        state.chat_history_state.scroll = 0;
        state.message_paging = MessagePaging {
            oldest_loaded_page: 1,
            loading: true,
            total: 0,
        };

        let memory = self.memory.clone();
        let sender = self.sender.clone();
        tokio::spawn(async move {
            let result = async {
                let total = memory.count_chat_messages(chat_id).await?;
                let last_page = total_pages(total, MESSAGE_PAGE_SIZE);
                memory
                    .load_chat_messages(chat_id, last_page, MESSAGE_PAGE_SIZE)
                    .await
            }
            .await
            .map_err(|e| e.to_string());
            let _ = sender.send(AppEvent::MessagesLoaded {
                chat_id,
                result,
                prepend: false,
            });
        });
    }

    fn load_older_messages(&self, state: &mut AppState) {
        let Some(chat_id) = state.active_chat_id() else {
            return;
        };
        if state.message_paging.loading || !state.message_paging.has_older() {
            return;
        }
        state.message_paging.loading = true;
        let page = state.message_paging.oldest_loaded_page - 1;

        let memory = self.memory.clone();
        let sender = self.sender.clone();
        tokio::spawn(async move {
            let result = memory
                .load_chat_messages(chat_id, page, MESSAGE_PAGE_SIZE)
                .await
                .map_err(|e| e.to_string());
            let _ = sender.send(AppEvent::MessagesLoaded {
                chat_id,
                result,
                prepend: true,
            });
        });
    }

    fn create_chat(&self, title: String, first_message: Option<String>) {
        let memory = self.memory.clone();
        let sender = self.sender.clone();
        tokio::spawn(async move {
            let result = memory.create_chat(&title).await.map_err(|e| e.to_string());
            let _ = sender.send(AppEvent::ChatCreated {
                result,
                first_message,
            });
        });
    }

    fn delete_chat(&self, chat_id: Uuid) {
        let memory = self.memory.clone();
        let sender = self.sender.clone();
        tokio::spawn(async move {
            let result = memory
                .delete_chat(chat_id)
                .await
                .map(|_| chat_id)
                .map_err(|e| e.to_string());
            let _ = sender.send(AppEvent::ChatDeleted { result });
        });
    }

    fn send_message(&self, state: &mut AppState, chat_id: Uuid, content: String) {
        state.entries.push(ChatEntry::Message(Message::new(
            chat_id,
            MessageRole::User,
            content.clone(),
        )));
        state.chat_history_state.scroll = 0;
        state.pending_chat = Some(chat_id);

        let agent = self.agent.clone();
        let sender = self.sender.clone();
        tokio::spawn(async move {
            let entry = match agent.handle_input(chat_id, &content).await {
                Ok(response) => {
                    ChatEntry::Message(Message::new(chat_id, MessageRole::Assistant, response))
                }
                Err(error) => ChatEntry::Error(error.to_string()),
            };
            let _ = sender.send(AppEvent::Reply { chat_id, entry });
        });
    }
}

pub async fn run(
    mut terminal: DefaultTerminal,
    agent: Arc<NannaiAgent>,
    memory: Arc<MemoryService>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut state = AppState::new();
    let (sender, mut receiver) = mpsc::unbounded_channel::<AppEvent>();
    let ctx = Ctx {
        agent,
        memory,
        sender,
    };

    ctx.load_chats(&mut state, 1, Selection::First, true);

    loop {
        while let Ok(app_event) = receiver.try_recv() {
            handle_app_event(&ctx, &mut state, app_event);
        }

        if state
            .notice
            .as_ref()
            .is_some_and(|notice| notice.created.elapsed() > NOTICE_TTL)
        {
            state.notice = None;
        }

        terminal.draw(|frame: &mut Frame<'_>| render(frame, &mut state))?;

        if !event::poll(Duration::from_millis(50))? {
            continue;
        }

        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }
            if !handle_key(&ctx, &mut state, key) {
                break;
            }
        }
    }

    Ok(())
}

fn handle_app_event(ctx: &Ctx, state: &mut AppState, app_event: AppEvent) {
    match app_event {
        AppEvent::ChatsLoaded {
            result,
            selection,
            open_first,
        } => {
            state.chat_list.loading = false;
            match result {
                // The page emptied (e.g. after a delete): step back to the last existing one.
                Ok(page) if page.items.is_empty() && page.page > 1 => {
                    let last = page.total_pages();
                    ctx.load_chats(state, last, Selection::Last, open_first);
                }
                Ok(page) => {
                    let list = &mut state.chat_list;
                    list.page = page.page;
                    list.total = page.total;
                    list.chats = page.items;
                    match selection {
                        Selection::Keep => {}
                        Selection::First => list.selected = 0,
                        Selection::Last => list.selected = list.chats.len().saturating_sub(1),
                        Selection::Id(id) => list.select_id(id),
                    }
                    list.clamp_selection();

                    // Keep the header in sync if the active chat is on this page.
                    if let Some(active) = state.active_chat.as_mut()
                        && let Some(fresh) = list.chats.iter().find(|c| c.id == active.id)
                    {
                        *active = fresh.clone();
                    }

                    if open_first
                        && state.active_chat.is_none()
                        && let Some(chat) = state.chat_list.chats.first().cloned()
                    {
                        ctx.open_chat(state, chat);
                    }
                }
                Err(error) => state.notify_error(format!("could not load chats: {error}")),
            }
        }

        AppEvent::MessagesLoaded {
            chat_id,
            result,
            prepend,
        } => {
            if state.active_chat_id() != Some(chat_id) {
                return;
            }
            state.message_paging.loading = false;
            match result {
                Ok(page) => {
                    let loaded = page.items.into_iter().map(ChatEntry::Message);
                    if prepend {
                        state.entries.splice(0..0, loaded);
                    } else {
                        state.entries = loaded.collect();
                    }
                    state.message_paging.oldest_loaded_page = page.page;
                    state.message_paging.total = page.total;
                }
                Err(error) => state.notify_error(format!("could not load messages: {error}")),
            }
        }

        AppEvent::ChatCreated {
            result,
            first_message,
        } => match result {
            Ok(chat) => {
                let chat_id = chat.id;
                state.active_chat = Some(chat);
                state.entries.clear();
                state.chat_history_state.scroll = 0;
                state.message_paging = MessagePaging {
                    oldest_loaded_page: 1,
                    loading: false,
                    total: 0,
                };
                state.focus = Focus::Chat;
                ctx.load_chats(state, 1, Selection::Id(chat_id), false);

                if let Some(content) = first_message {
                    ctx.send_message(state, chat_id, content);
                } else {
                    state.notify("chat created");
                }
            }
            Err(error) => {
                state.notify_error(format!("could not create chat: {error}"));
                // Restore an unsent first message so it is not lost.
                if let Some(content) = first_message
                    && state.input.is_empty()
                {
                    state.input = content;
                }
            }
        },

        AppEvent::ChatDeleted { result } => match result {
            Ok(chat_id) => {
                if state.active_chat_id() == Some(chat_id) {
                    state.active_chat = None;
                    state.entries.clear();
                    state.message_paging.total = 0;
                    state.message_paging.oldest_loaded_page = 1;
                    state.message_paging.loading = false;
                }
                let page = state.chat_list.page;
                ctx.load_chats(state, page, Selection::Keep, false);
                state.notify("chat deleted");
            }
            Err(error) => state.notify_error(format!("could not delete chat: {error}")),
        },

        AppEvent::Reply { chat_id, entry } => {
            if state.pending_chat == Some(chat_id) {
                state.pending_chat = None;
            }
            if matches!(entry, ChatEntry::Message(_)) {
                // The chat just had activity, so it moved to the top of the list.
                // Reload the current page and keep the cursor on the same chat.
                let selection = state
                    .chat_list
                    .selected_chat()
                    .map_or(Selection::Keep, |chat| Selection::Id(chat.id));
                let page = state.chat_list.page;
                ctx.load_chats(state, page, selection, false);
            }

            if state.active_chat_id() == Some(chat_id) {
                if matches!(entry, ChatEntry::Message(_)) {
                    // Both the user message and the reply are now persisted.
                    state.message_paging.total += 2;
                }
                state.entries.push(entry);
            } else if let ChatEntry::Error(error) = entry {
                state.notify_error(error);
            } else {
                state.notify("nannai replied in another chat");
            }
        }
    }
}

/// Returns false when the app should quit.
fn handle_key(ctx: &Ctx, state: &mut AppState, key: KeyEvent) -> bool {
    if let (KeyCode::Char('q'), KeyModifiers::CONTROL) = (key.code, key.modifiers) {
        return false;
    }

    if state.modal.is_some() {
        handle_modal_key(ctx, state, key);
        return true;
    }

    match (key.code, key.modifiers) {
        (KeyCode::Tab | KeyCode::BackTab, _) => {
            state.focus = match state.focus {
                Focus::Chat => Focus::Sidebar,
                Focus::Sidebar => Focus::Chat,
            };
            if state.focus == Focus::Sidebar
                && let Some(id) = state.active_chat_id()
            {
                state.chat_list.select_id(id);
            }
        }
        (KeyCode::Char('n'), KeyModifiers::CONTROL) => open_new_chat_modal(state),
        _ => match state.focus {
            Focus::Sidebar => handle_sidebar_key(ctx, state, key),
            Focus::Chat => handle_chat_key(ctx, state, key),
        },
    }

    true
}

fn open_new_chat_modal(state: &mut AppState) {
    state.modal = Some(Modal::NewChat {
        name: String::new(),
    });
}

fn handle_modal_key(ctx: &Ctx, state: &mut AppState, key: KeyEvent) {
    let Some(modal) = state.modal.as_mut() else {
        return;
    };

    match modal {
        Modal::NewChat { name } => match (key.code, key.modifiers) {
            (KeyCode::Esc, _) => state.modal = None,
            (KeyCode::Enter, _) => {
                let title = name.trim();
                let title = if title.is_empty() {
                    DEFAULT_CHAT_TITLE.to_string()
                } else {
                    title.to_string()
                };
                state.modal = None;
                ctx.create_chat(title, None);
            }
            (KeyCode::Backspace, _) => {
                name.pop();
            }
            (KeyCode::Char(c), KeyModifiers::NONE | KeyModifiers::SHIFT)
                if name.chars().count() < MAX_CHAT_TITLE =>
            {
                name.push(c);
            }
            _ => {}
        },
        Modal::ConfirmDelete { chat } => match key.code {
            KeyCode::Char('y' | 'Y') | KeyCode::Enter => {
                let chat_id = chat.id;
                state.modal = None;
                ctx.delete_chat(chat_id);
            }
            KeyCode::Char('n' | 'N') | KeyCode::Esc => state.modal = None,
            _ => {}
        },
    }
}

fn handle_sidebar_key(ctx: &Ctx, state: &mut AppState, key: KeyEvent) {
    let list = &mut state.chat_list;

    match key.code {
        KeyCode::Up | KeyCode::Char('k') => {
            if list.selected == 0 && list.page > 1 && !list.loading {
                let page = list.page - 1;
                ctx.load_chats(state, page, Selection::Last, false);
            } else {
                list.select_previous();
            }
        }
        KeyCode::Down | KeyCode::Char('j') => {
            let at_end = list.selected + 1 >= list.chats.len();
            if at_end && list.page < list.total_pages() && !list.loading {
                let page = list.page + 1;
                ctx.load_chats(state, page, Selection::First, false);
            } else {
                list.select_next();
            }
        }
        KeyCode::Left | KeyCode::Char('h') | KeyCode::PageUp => {
            if list.page > 1 && !list.loading {
                let page = list.page - 1;
                ctx.load_chats(state, page, Selection::First, false);
            }
        }
        KeyCode::Right | KeyCode::Char('l') | KeyCode::PageDown => {
            if list.page < list.total_pages() && !list.loading {
                let page = list.page + 1;
                ctx.load_chats(state, page, Selection::First, false);
            }
        }
        KeyCode::Home | KeyCode::Char('g') => {
            if list.page != 1 && !list.loading {
                ctx.load_chats(state, 1, Selection::First, false);
            } else {
                list.selected = 0;
            }
        }
        KeyCode::End | KeyCode::Char('G') => {
            let last = list.total_pages();
            if list.page != last && !list.loading {
                ctx.load_chats(state, last, Selection::Last, false);
            } else {
                list.selected = list.chats.len().saturating_sub(1);
            }
        }
        KeyCode::Enter => {
            if let Some(chat) = list.selected_chat().cloned() {
                if state.active_chat_id() != Some(chat.id) {
                    ctx.open_chat(state, chat);
                }
                state.focus = Focus::Chat;
            }
        }
        KeyCode::Char('n') => open_new_chat_modal(state),
        KeyCode::Char('d') | KeyCode::Delete => {
            if let Some(chat) = list.selected_chat().cloned() {
                if state.pending_chat == Some(chat.id) {
                    state.notify_error("wait for nannai to reply before deleting this chat");
                } else {
                    state.modal = Some(Modal::ConfirmDelete { chat });
                }
            }
        }
        KeyCode::Char('r') => {
            let page = list.page;
            ctx.load_chats(state, page, Selection::Keep, false);
        }
        KeyCode::Esc => state.focus = Focus::Chat,
        _ => {}
    }
}

fn handle_chat_key(ctx: &Ctx, state: &mut AppState, key: KeyEvent) {
    match (key.code, key.modifiers) {
        (KeyCode::Enter, _) => {
            let content = state.input.trim().to_string();
            if content.is_empty() || state.pending_chat.is_some() {
                return;
            }

            match state.active_chat_id() {
                Some(chat_id) => {
                    // Wait for the initial page so the local message is not overwritten.
                    if state.message_paging.loading && state.entries.is_empty() {
                        return;
                    }
                    state.input.clear();
                    ctx.send_message(state, chat_id, content);
                }
                None => {
                    // No chat yet: create one named after the first message, then send it.
                    state.input.clear();
                    let title = truncate(&content, 40);
                    ctx.create_chat(title, Some(content));
                }
            }
        }

        (KeyCode::Backspace, _) => {
            state.input.pop();
        }

        (KeyCode::Up, _) => scroll_up(ctx, state, 1),
        (KeyCode::Down, _) => scroll_down(state, 1),
        (KeyCode::PageUp, _) => {
            let step = state.chat_history_state.viewport_height.saturating_sub(2).max(1);
            scroll_up(ctx, state, step);
        }
        (KeyCode::PageDown, _) => {
            let step = state.chat_history_state.viewport_height.saturating_sub(2).max(1);
            scroll_down(state, step);
        }
        (KeyCode::End, _) => state.chat_history_state.scroll = 0,

        (KeyCode::Char(character), KeyModifiers::NONE | KeyModifiers::SHIFT) => {
            state.input.push(character);
        }

        _ => {}
    }
}

fn scroll_up(ctx: &Ctx, state: &mut AppState, lines: u16) {
    if state.chat_history_state.at_top {
        ctx.load_older_messages(state);
    }
    state.chat_history_state.scroll = state.chat_history_state.scroll.saturating_add(lines);
}

fn scroll_down(state: &mut AppState, lines: u16) {
    state.chat_history_state.scroll = state.chat_history_state.scroll.saturating_sub(lines);
}

fn hints(state: &AppState) -> &'static [(&'static str, &'static str)] {
    if state.modal.is_some() {
        return &[("^q", "exit")];
    }
    match state.focus {
        Focus::Sidebar => &[
            ("↑↓", "select"),
            ("←→", "page"),
            ("↵", "open"),
            ("n", "new"),
            ("d", "delete"),
            ("r", "refresh"),
            ("tab", "chat"),
            ("^q", "exit"),
        ],
        Focus::Chat => &[
            ("↑↓", "scroll"),
            ("↵", "send"),
            ("^n", "new chat"),
            ("tab", "chats"),
            ("^q", "exit"),
        ],
    }
}

fn render(frame: &mut Frame, state: &mut AppState) {
    let complete = frame.area();

    let [content] = Layout::horizontal([Constraint::Fill(1)])
        .margin(1)
        .areas(complete);

    Block::new()
        .bg(ColorScheme::DARK_RIFT)
        .render(complete, frame.buffer_mut());

    Outline::new(hints(state), state.notice.as_ref()).render(complete, frame.buffer_mut());

    let content = Rect {
        x: content.x + 1,
        width: content.width.saturating_sub(2),
        ..content
    };

    let (sidebar_area, main_area) = if content.width >= MIN_SPLIT_WIDTH {
        let [sidebar, _, main] = Layout::horizontal([
            Constraint::Length(SIDEBAR_WIDTH),
            Constraint::Length(2),
            Constraint::Fill(1),
        ])
        .areas(content);
        (Some(sidebar), Some(main))
    } else if state.focus == Focus::Sidebar {
        (Some(content), None)
    } else {
        (None, Some(content))
    };

    if let Some(area) = sidebar_area {
        ChatList::new(
            &state.chat_list,
            state.active_chat_id(),
            state.focus == Focus::Sidebar && state.modal.is_none(),
        )
        .render(area, frame.buffer_mut());
    }

    let mut cursor = None;

    if let Some(area) = main_area {
        let [header_area, _, history_area, _, input_area] = Layout::vertical([
            Constraint::Length(2),
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
            Constraint::Length(3),
        ])
        .areas(area);

        ChatHeader::new(state.active_chat.as_ref(), state.message_paging.total)
            .render(header_area, frame.buffer_mut());

        let waiting = state.waiting();
        let placeholder = if state.active_chat.is_some() {
            "no messages yet — say hi"
        } else {
            "start typing to create a new chat"
        };

        ChatHistory::new(&state.entries, waiting)
            .older(
                state.message_paging.has_older(),
                state.message_paging.loading && state.active_chat.is_some(),
            )
            .placeholder(placeholder)
            .render(
                history_area,
                frame.buffer_mut(),
                &mut state.chat_history_state,
            );

        let busy = state.pending_chat.is_some();
        let message_input = MessageInput::new(&state.input, busy);
        if state.focus == Focus::Chat && !busy {
            cursor = Some(message_input.cursor_position(input_area));
        }
        message_input.render(input_area, frame.buffer_mut());
    }

    if let Some(modal) = state.modal.as_ref() {
        let view = ModalView::new(modal);
        let area = view.area(complete);
        cursor = view.cursor_position(area);
        view.render(area, frame.buffer_mut());
    }

    if let Some(position) = cursor {
        frame.set_cursor_position(position);
    }
}
