use crate::{
    directory_list::{ParentDirEntry, ParentDirListDelegate},
    file_list::{FileItem, FileListDelegate},
};
use gpui_kit::{
    Entity, Role,
    assets::IconName,
    base::{
        IndexPath, ScrollbarHandle, Tabs, h_flex,
        input::{InputBaseState, InputMode, InputState},
        v_flex,
    },
    component::{
        Icon, Root, Sizable, Theme, ThemeMode, ThemeRegistry, TitleBar, WindowExt,
        breadcrumb::Breadcrumb,
        button::{Button, ButtonVariants},
        input::Input,
        kbd::Kbd,
        label::Label,
        list::{List, ListState},
        notification::NotificationType,
        separator::Separator,
        status_bar::StatusBar,
        tab::{Tab, TabBar},
        table::{
            Table, TableBody, TableCaption, TableCell, TableFooter, TableHead, TableHeader,
            TableRow,
        },
    },
    prelude::FluentBuilder,
    *,
};
use xdg_mime::SharedMimeInfo;
use std::{collections::HashMap, fs, os::unix::fs::MetadataExt, process::Command};
use std::{
    fs::File,
    path::{Path, PathBuf},
};

mod directory_list;
mod file_list;

// a bit ugly, but might work
#[derive(Clone, Copy)]
enum KbdState {
    Normal,
    GPressed,
    MPressed,
    QuotePressed,
    CPressed,
}
struct TabState {
    current_directory: PathBuf,
}
struct Weltall {
    show_parent: bool,
    show_help: bool,
    show_search: bool,
    in_dialog: bool,
    current_tab_idx: usize,
    kbd_state: KbdState,
    tabs: Vec<TabState>,
    yank_buffer: Vec<PathBuf>,
    // current_directory: PathBuf,
    parent_directory_list: Entity<ListState<ParentDirListDelegate>>,
    file_list: Entity<ListState<FileListDelegate>>,
    on_dialog_commit: fn(&WeakEntity<Weltall>, &mut Window, &mut App) -> (),
    on_dialog_cancel: fn(&WeakEntity<Weltall>, &mut Window, &mut App) -> (),
    new_file_state: Entity<InputState>,
    bookmarks: HashMap<String, PathBuf>,
    mime_db: SharedMimeInfo,
    // search_focus: FocusHandle,
    // search_state: Entity<InputState>,
    // focus_handle: FocusHandle
}
impl Weltall {
    fn set_active_tab(&mut self, ix: usize, window: &mut Window, cx: &mut Context<'_, Weltall>) {
        self.current_tab_idx = ix;
        // refresh_file_list(&cx.entity().downgrade(), window, cx);
        cx.notify();
    }

    fn current_directory(&self) -> &PathBuf {
        &self.tabs[self.current_tab_idx].current_directory
    }
    fn current_directory_mut(&mut self) -> &mut PathBuf {
        &mut self.tabs[self.current_tab_idx].current_directory
    }
}

impl Render for Weltall {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .id("weltall")
            // .track_focus(&self.focus_handle)
            // .on_action(cx.listener(|this, _: &SelectItem, window, cx| {}))
            .size_full()
            .child(
                TitleBar::new()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .child(self.current_directory().to_str().expect("ok").to_string()), // .child(Breadcrumb::new().child("/").child("foo").child("psx")),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .px_2()
                            .gap_2()
                            .child(
                                TabBar::new("tabs")
                                    .underline()
                                    // .on_click(cx.listener(|this, ix: &usize, window, cx| {
                                    //     this.set_active_tab(*ix, window, cx);
                                    // }))
                                    .selected_index(self.current_tab_idx)
                                    .child("1")
                                    .child("2")
                                    .child("3")
                                    .child("4")
                                    .child("5"),
                            )
                            .child(Button::new("main-menu").icon(IconName::Menu)),
                    ),
            )
            .child(
                h_flex()
                    .size_full()
                    .items_stretch() // Ensures columns fill row height instead of centering
                    .when(self.show_parent, |this| {
                        this.child(
                            // Smaller left column (fixed 220px)
                            v_flex()
                                .w(px(220.))
                                .flex_none()
                                .child(List::new(&self.parent_directory_list).flex_1()),
                        )
                        .child(Separator::vertical())
                    })
                    .child(
                        // Larger right column (takes all remaining width)
                        v_flex()
                            .flex_1()
                            // .child(
                            //     div()
                            //         .child(
                            //             Input::new(&self.search_state)
                            //                 .cleanable(true)
                            //                 .prefix(Icon::new(IconName::Search).small()),
                            //         )
                            //         .track_focus(&self.search_focus),
                            // )
                            .min_w_0() // Allows shrinking if content is wide
                            .child(List::new(&self.file_list)),
                    ), // div()
                       //     .flex()
                       //     .flex_col()
                       //     // .items_center()
                       //     // .justify_center()
                       //     .size_full()
                       //     .gap_4()
                       //     .child(Label::new(format!("Count: {}", self.count)))
                       //     .child(
                       //         Button::new("increment")
                       //             .label("Increment")
                       //             .on_click(cx.listener(|this, _, _, cx| {
                       //                 this.count += 1;
                       //                 cx.notify();
                       //             })),
                       //     ),
            )
            .child(
                StatusBar::new()
                    .left(
                        Button::new("toggle-parent")
                            .ghost()
                            .xsmall()
                            .icon(if self.show_parent {
                                IconName::PanelLeftOpen
                            } else {
                                IconName::PanelLeftClose
                            })
                            .tooltip(if self.show_parent {
                                "Show parent dir"
                            } else {
                                "Hide parent dir"
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.show_parent = !this.show_parent;
                                cx.notify();
                            })),
                    )
                    .right(
                        Button::new("help")
                            .ghost()
                            .xsmall()
                            .label("Halp!?")
                            .on_click(cx.listener(move |_, _, window, cx| {
                                window.open_dialog(cx, move |dialog, _, _| {
                                    dialog.child("help dialog")
                                });
                            })), // .on_click()
                                 // .on_click(cx.listener(|this, _, _, cx| {
                                 //     this.show_help = !this.show_help;
                                 //     cx.notify();
                                 // })),
                    ), // .text()
                       // .icon(IconName::CircleCheck)) // .left(self.render_line_number_button(window, cx))
                       // .left(self.render_soft_wrap_button(window, cx))
                       // .left(self.render_show_whitespaces_button(window, cx))
                       // .left(self.render_indent_guides_button(window, cx))
                       // .left(self.render_folding_button(window, cx))
                       // .left(self.render_readonly_button(window, cx))
                       // .left(self.render_scroll_beyond_last_line_button(window, cx))
                       // .left(self.render_cursor_surrounding_lines_button(window, cx))
                       // .right(self.render_go_to_line_button(window, cx)),
            )
    }
}
fn get_parent_entries<P>(path: P) -> Vec<ParentDirEntry>
where
    P: AsRef<Path>,
{
    let xs = fs::read_dir(path).expect("ok");
    let mut res = vec![];
    for x in xs {
        let dir_entry = x.expect("ok");
        res.push(ParentDirEntry {
            name: dir_entry.file_name().into_string().expect("ok"),
            is_dir: dir_entry.file_type().expect("ok").is_dir(),
        });
    }
    res.sort_by(|x, y| y.is_dir.cmp(&x.is_dir).then(x.name.cmp(&y.name)));
    res
}

fn get_file_items<P>(path: P, mime_db: &SharedMimeInfo) -> Vec<FileItem>
where
    P: AsRef<Path>,
{
    let xs = fs::read_dir(path).expect("ok");
    let mut res = vec![];
    for x in xs {
        let dir_entry = x.expect("ok");
        // dir_entry.path()
        let metadata = dir_entry.metadata().expect("ok");
        let is_dir = dir_entry.file_type().expect("ok").is_dir();
        let file_type = if is_dir {
            "".to_string()
        } else {
            let mime_types = mime_db.get_mime_types_from_file_name(&dir_entry.file_name().to_string_lossy());
            if let Some(mime) = mime_types.first() {
                let icon_names = mime_db.lookup_icon_names(mime);
                if let Some(icon) = icon_names.first() {
                    icon.clone()
                } else {
                   "text-x-generic".to_string()
                }
            } else {
                "text-x-generic".to_string()
            }
            // mime_db.guess_mime_type().path(dir_entry.path());
            // let kind = infer::get_from_path(dir_entry.path()).unwrap_or(None);
            //     // .expect("file read successfully");
            // if let Some(kind) = kind {
            //    kind.mime_type().to_string().replace('/', "-")
            // } else {
            //     let guess = mime_guess::from_path(dir_entry.path());
            //     if let Some(mime) =  guess.first() {
            //         mime.to_string()
            //     } else {
            //        "text-x-generic".to_string()
            //     }
            //     
            // }
        };
        // println!(">> {} - {}", dir_entry.path().to_str().unwrap_or(""), file_type);
        res.push(FileItem {
            name: dir_entry.file_name().into_string().expect("ok"),
            is_dir,
            size: metadata.size(),
            mod_date: metadata.mtime(),
            file_type,
        });
    }
    res.sort_by(|x, y| y.is_dir.cmp(&x.is_dir).then(x.name.cmp(&y.name)));
    res
}

// actions!(
//     weltall,
//     [ToggleSearch, SelectItem, CreateFile, CreateDirectory, Halp]
// );

fn main() {
    gpui_kit::application()
        // Register default Lucide icons so component icons don't render blank
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            // Initialize gpui-kit layers and global theme before opening windows
            gpui_kit::init(cx);

            // 2. Apply the built-in dark theme
            // Theme::change(ThemeMode::Dark, None, cx);
            // cx.refresh_windows();

            let target = SharedString::from("Tokyo Night");
            let _ = ThemeRegistry::watch_dir("./themes".into(), cx, move |cx| {
                if let Some(cfg) = ThemeRegistry::global(cx).themes().get(&target).cloned() {
                    Theme::update(cx, |t| t.apply_config(&cfg));
                    cx.refresh_windows();
                }
            });

            // cx.bind_keys([
            //     KeyBinding::new("a", CreateFile, None),
            //     KeyBinding::new("A", CreateDirectory, None),
            //     KeyBinding::new("h", GoBack, None),
            //     KeyBinding::new("j", GoDown, None),
            //     KeyBinding::new("k", GoUp, None),
            //     KeyBinding::new("l", GoInto, None),
            //     KeyBinding::new("space", SelectItem, None),
            //     KeyBinding::new("/", ToggleSearch, None),
            //     KeyBinding::new("?", Halp, None),
            // ]);

            gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
                let current_directory = std::env::current_dir().expect("in a directory");
                let mut parent_directory = current_directory.clone();
                parent_directory.pop(); // FIXME: may be empty
                let delegate = ParentDirListDelegate {
                    items: get_parent_entries(&parent_directory),
                    selected_index: None,
                };
                let mime_db = SharedMimeInfo::new();
                let list_state = cx.new(|cx| ListState::new(delegate, window, cx));
                let fl_delegate = FileListDelegate {
                    _items: get_file_items(&current_directory, &mime_db),
                    matched_items: get_file_items(&current_directory, &mime_db),
                    selected_index: None,
                };
                let fl_state = cx.new(|cx| ListState::new(fl_delegate, window, cx).multiple(true)); // searchable..

                let new_file_state =
                    cx.new(|cx| InputState::new(window, cx).placeholder("enter file name"));

                let tabs = vec![
                    TabState {
                        current_directory: current_directory.clone(),
                    },
                    TabState {
                        current_directory: current_directory.clone(),
                    },
                    TabState {
                        current_directory: current_directory.clone(),
                    },
                    TabState {
                        current_directory: current_directory.clone(),
                    },
                    TabState {
                        current_directory: current_directory.clone(),
                    },
                ];


                // let search_focus = cx.focus_handle().tab_stop(true);
                let view = cx.new(|_| Weltall {
                    show_parent: true,
                    show_help: false,
                    show_search: false,
                    in_dialog: false,
                    kbd_state: KbdState::Normal,
                    current_tab_idx: 0,
                    parent_directory_list: list_state,
                    file_list: fl_state,
                    on_dialog_commit: noop,
                    on_dialog_cancel: noop,
                    new_file_state,
                    yank_buffer: vec![],
                    bookmarks: HashMap::new(),
                    mime_db,
                    tabs, // search_focus,
                          // search_state,
                          // focus_handle: FocusHandle::ne(&self, other)
                });
                // window.focus(&cx.focus_handle(), cx);
                let weak_weltall = view.downgrade();

                cx.intercept_keystrokes(move |event, window, cx| {
                    let (kbd_state, in_dialog, on_dialog_cancel, on_dialog_commit) = weak_weltall
                        .read_with(cx, |state, _| {
                            (
                                state.kbd_state,
                                state.in_dialog,
                                state.on_dialog_cancel,
                                state.on_dialog_commit,
                            )
                        })
                        .ok()
                        .expect("ok");
                    if in_dialog {
                        // trap only esc, and enter..
                        if event.keystroke.key == "escape" {
                            on_dialog_cancel(&weak_weltall, window, cx);
                            cx.stop_propagation();
                        } else if event.keystroke.key == "enter" {
                            on_dialog_commit(&weak_weltall, window, cx);
                            cx.stop_propagation();
                        }
                        return;
                    }
                    match kbd_state {
                        KbdState::Normal => {
                            if event.keystroke.key == "g" && event.keystroke.modifiers.shift {
                                weak_weltall
                                    .update(cx, |state, cx| {
                                        state.file_list.update(cx, |state, cx| {
                                            let num_items = state.delegate().matched_items.len();
                                            let idx = base::IndexPath {
                                                section: 0,
                                                row: num_items - 1,
                                                column: 0,
                                            };
                                            state.set_right_clicked_index(Some(idx), window, cx);
                                            state.scroll_to_item(
                                                idx,
                                                ScrollStrategy::Bottom,
                                                window,
                                                cx,
                                            );
                                            cx.notify();
                                        });
                                    })
                                    .ok();

                                cx.stop_propagation();
                            } else if event.keystroke.key == "g" && !event.keystroke.modifiers.shift
                            {
                                weak_weltall
                                    .update(cx, |state, _| {
                                        state.kbd_state = KbdState::GPressed;
                                    })
                                    .ok();
                                cx.stop_propagation();
                            } else if event.keystroke.key == "m" && !event.keystroke.modifiers.shift
                            {
                                weak_weltall
                                    .update(cx, |state, _| {
                                        state.kbd_state = KbdState::MPressed;
                                    })
                                    .ok();
                                cx.stop_propagation();
                            } else if event.keystroke.key == "c" && !event.keystroke.modifiers.shift
                            {
                                weak_weltall
                                    .update(cx, |state, _| {
                                        state.kbd_state = KbdState::CPressed;
                                    })
                                    .ok();
                                cx.stop_propagation();
                            } else if event.keystroke.key == "'" && !event.keystroke.modifiers.shift
                            {
                                weak_weltall
                                    .update(cx, |state, _| {
                                        state.kbd_state = KbdState::QuotePressed;
                                    })
                                    .ok();
                                cx.stop_propagation();
                            } else if event.keystroke.key == "u"
                                && event.keystroke.modifiers.control
                            {
                                scroll_up(&weak_weltall, window, cx);
                                cx.stop_propagation();
                            } else if event.keystroke.key == "d"
                                && event.keystroke.modifiers.control
                            {
                                scroll_down(&weak_weltall, window, cx);
                                cx.stop_propagation();
                            } else if event.keystroke.key == "h" {
                                go_back(&weak_weltall, window, cx);
                                cx.stop_propagation();
                            } else if event.keystroke.key == "l" {
                                go_forward(&weak_weltall, window, cx);
                                cx.stop_propagation();
                            } else if event.keystroke.key == "j" {
                                go_down(&weak_weltall, window, cx);
                                cx.stop_propagation();
                            } else if event.keystroke.key == "k" {
                                go_up(&weak_weltall, window, cx);
                                cx.stop_propagation();
                            } else if event.keystroke.key == "enter" {
                                open_file(&weak_weltall, window, cx);
                                cx.stop_propagation();
                            } else if event.keystroke.key == "space" {
                                select_item(&weak_weltall, window, cx);
                                cx.stop_propagation();
                            } else if event.keystroke.key == "/" {
                                toggle_search(&weak_weltall, window, cx);
                                cx.stop_propagation();
                            } else if event.keystroke.key == "?" {
                                show_help(&weak_weltall, window, cx);
                                cx.stop_propagation();
                            } else if event.keystroke.key == "q" {
                                quit(&weak_weltall, window, cx);
                                cx.stop_propagation();
                            } else if event.keystroke.key == "a" && event.keystroke.modifiers.shift
                            {
                                add_directory(&weak_weltall, window, cx);
                                cx.stop_propagation();
                            } else if event.keystroke.key == "a" {
                                add_file(&weak_weltall, window, cx);
                                cx.stop_propagation();
                            } else if event.keystroke.key == "r" {
                                rename_file(&weak_weltall, window, cx);
                                cx.stop_propagation();
                            } else if event.keystroke.key == "d" {
                                delete_file(&weak_weltall, window, cx);
                                cx.stop_propagation();
                            } else if event.keystroke.key == "y" {
                                yank_file(&weak_weltall, window, cx);
                                cx.stop_propagation();
                            } else if event.keystroke.key == "p" && event.keystroke.modifiers.shift
                            {
                                move_file(&weak_weltall, window, cx);
                                cx.stop_propagation();
                            } else if event.keystroke.key == "p" && !event.keystroke.modifiers.shift
                            {
                                copy_file(&weak_weltall, window, cx);
                                cx.stop_propagation();
                            } else if event.keystroke.key == "1"
                                && event.keystroke.modifiers.control
                            {
                                let weltall = weak_weltall.upgrade().expect("upgradable");
                                weltall.update(cx, |this, cx| {
                                    this.set_active_tab(0, window, cx);
                                });
                                refresh_file_and_parent_list(&weak_weltall, window, cx);
                                cx.stop_propagation();
                            } else if event.keystroke.key == "2"
                                && event.keystroke.modifiers.control
                            {
                                let weltall = weak_weltall.upgrade().expect("upgradable");
                                weltall.update(cx, |this, cx| {
                                    this.set_active_tab(1, window, cx);
                                });
                                refresh_file_and_parent_list(&weak_weltall, window, cx);
                                cx.stop_propagation();
                            } else if event.keystroke.key == "3"
                                && event.keystroke.modifiers.control
                            {
                                let weltall = weak_weltall.upgrade().expect("upgradable");
                                weltall.update(cx, |this, cx| {
                                    this.set_active_tab(2, window, cx);
                                });
                                refresh_file_and_parent_list(&weak_weltall, window, cx);
                                cx.stop_propagation();
                            } else if event.keystroke.key == "4"
                                && event.keystroke.modifiers.control
                            {
                                let weltall = weak_weltall.upgrade().expect("upgradable");
                                weltall.update(cx, |this, cx| {
                                    this.set_active_tab(3, window, cx);
                                });
                                refresh_file_and_parent_list(&weak_weltall, window, cx);
                                cx.stop_propagation();
                            } else if event.keystroke.key == "5"
                                && event.keystroke.modifiers.control
                            {
                                let weltall = weak_weltall.upgrade().expect("upgradable");
                                weltall.update(cx, |this, cx| {
                                    this.set_active_tab(4, window, cx);
                                });
                                refresh_file_and_parent_list(&weak_weltall, window, cx);
                                cx.stop_propagation();
                            }
                        }
                        KbdState::GPressed => {
                            if event.keystroke.key == "g" && !event.keystroke.modifiers.shift {
                                weak_weltall
                                    .update(cx, |state, cx| {
                                        state.file_list.update(cx, |state, cx| {
                                            // let num_items = state.delegate().items.len();
                                            let idx = base::IndexPath {
                                                section: 0,
                                                row: 0,
                                                column: 0,
                                            };
                                            state.set_right_clicked_index(Some(idx), window, cx);
                                            state.scroll_to_item(
                                                idx,
                                                ScrollStrategy::Bottom,
                                                window,
                                                cx,
                                            );
                                            cx.notify();
                                        });
                                    })
                                    .ok();
                                cx.stop_propagation();
                            } else if event.keystroke.key == "l" {
                                go_to_location(&weak_weltall, window, cx);
                                cx.stop_propagation();
                            } else if event.keystroke.key == "z" {
                                go_to_zoxide(&weak_weltall, window, cx);
                                cx.stop_propagation();
                            } else {
                            }
                            weak_weltall
                                .update(cx, |state, _| {
                                    state.kbd_state = KbdState::Normal;
                                })
                                .ok();
                            cx.stop_propagation();
                        }
                        KbdState::MPressed => {
                            let key = &event.keystroke.key;
                            bookmark(key, &weak_weltall, window, cx);
                            weak_weltall
                                .update(cx, |state, _| {
                                    state.kbd_state = KbdState::Normal;
                                })
                                .ok();

                            cx.stop_propagation();
                        }
                        KbdState::QuotePressed => {
                            let key = &event.keystroke.key;
                            go_to_bookmark(key, &weak_weltall, window, cx);
                            weak_weltall
                                .update(cx, |state, _| {
                                    state.kbd_state = KbdState::Normal;
                                })
                                .ok();

                            cx.stop_propagation();
                        }
                        KbdState::CPressed => {
                            if event.keystroke.key == "p" && !event.keystroke.modifiers.shift {
                                copy_path(&weak_weltall, window, cx);
                            } else if event.keystroke.key == "n" {
                                copy_name(&weak_weltall, window, cx);
                            } else {
                            }
                            weak_weltall
                                .update(cx, |state, _| {
                                    state.kbd_state = KbdState::Normal;
                                })
                                .ok();
                            cx.stop_propagation();
                        }
                    }

                    // weak_entity.read_with(cx, |state, cx| {
                    //     // state.
                    // });

                    // if event.keystroke.key == "escape" {
                    //     // Handle global escape
                    //     cx.stop_propagation();
                    // }
                })
                .detach();

                cx.new(|cx| Root::new(view, window, cx))
            })
            .detach_and_log_err(cx);

            cx.activate(true);
        });
}

fn go_back(weak_weltall: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    weak_weltall
        .update(cx, |state, cx| {
            let file_list = state.file_list.clone();
            let parent_directory_list = state.parent_directory_list.clone();

            let prev_dir = state.current_directory().iter().last().expect("ok");
            let prev_dir = prev_dir.to_str().expect("ok").to_string();
            if state.current_directory_mut().pop() {
                let current_path = state.current_directory().clone();
                cx.spawn_in(window, async move |this, cx| {
                    let mut parent_directory = current_path.clone();
                    if parent_directory.pop() {
                        let xs = get_parent_entries(&parent_directory);
                        parent_directory_list.update(cx, |state, cx| {
                            state.delegate_mut().items = xs;
                            cx.notify();
                        });
                    } else {
                        parent_directory_list.update(cx, |state, cx| {
                            state.delegate_mut().items = vec![];
                            cx.notify();
                        });
                    }
                    let xs = this.read_with(cx, |this, _cx| {
                       get_file_items(&current_path, &this.mime_db)
                    }).expect("Ok");
                    file_list
                        .update_in(cx, |state, window, cx| {
                            state.delegate_mut()._items = xs;
                            state.delegate_mut().clone_items();
                            let prev = state
                                .delegate()
                                ._items
                                .iter()
                                .enumerate()
                                .find(|(_, x)| x.name == prev_dir);
                            if let Some((idx, _)) = prev {
                                state.set_right_clicked_index(
                                    Some(IndexPath {
                                        section: 0,
                                        row: idx,
                                        column: 0,
                                    }),
                                    window,
                                    cx,
                                );
                                state.scroll_to_item(
                                    IndexPath {
                                        section: 0,
                                        row: idx,
                                        column: 0,
                                    },
                                    ScrollStrategy::Top,
                                    window,
                                    cx,
                                );
                            }
                            cx.notify();
                        })
                        .ok();
                    // if this.is_upgradable() {
                    //     let weltall = this.upgrade().expect("ok");
                    // }
                })
                .detach();
            }
        })
        .ok();
}
fn go_forward(weak_weltall: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    weak_weltall
        .update(cx, |this, cx| {
            let file_list = this.file_list.clone();
            let parent_directory_list = this.parent_directory_list.clone();

            let maybe_dir = this.file_list.read_with(cx, |state, _| {
                state
                    .right_clicked_index()
                    .map(|idx| state.delegate().matched_items[idx.row].clone())
                    .filter(|x| x.is_dir)
            });

            if let Some(dir) = maybe_dir {
                let parent_directory = this.current_directory().clone();
                this.current_directory_mut().push(dir.name);
                let current_path = this.current_directory().clone();
                cx.spawn_in(window, async move |this, cx| {
                    // let mut parent_directory = current_path.clone();
                    let xs = get_parent_entries(&parent_directory);
                    parent_directory_list.update(cx, |state, cx| {
                        state.delegate_mut().items = xs;
                        cx.notify();
                    });
                    let xs = this.read_with(cx, |this, _cx| {
                       get_file_items(&current_path, &this.mime_db)
                    }).expect("Ok");
                    // let xs = get_file_items(&current_path);
                    file_list
                        .update_in(cx, |state, window, cx| {
                            state.delegate_mut()._items = xs;
                            state.delegate_mut().clone_items();
                            state.set_right_clicked_index(None, window, cx);
                            cx.notify();
                        })
                        .ok();
                })
                .detach();
            }
        })
        .ok();
}
fn go_down(weak_weltall: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    weak_weltall
        .update(cx, |this, cx| {
            this.file_list.update(cx, |state, cx| {
                let num_items = state.delegate().matched_items.len();
                // state.selected_indices(cx)
                if let Some(idx) = state.right_clicked_index() {
                    let idx = idx.row((num_items - 1).min(idx.row + 1));
                    state.set_right_clicked_index(Some(idx), window, cx);
                    state.scroll_to_item(idx, ScrollStrategy::Bottom, window, cx);
                } else {
                    let idx = base::IndexPath {
                        section: 0,
                        row: 0,
                        column: 0,
                    };
                    state.set_right_clicked_index(Some(idx), window, cx);
                    state.scroll_to_item(idx, ScrollStrategy::Bottom, window, cx);
                }
                cx.notify();
            });
        })
        .ok();
}
fn go_up(weak_weltall: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    weak_weltall
        .update(cx, |this, cx| {
            this.file_list.update(cx, |state, cx| {
                if let Some(idx) = state.right_clicked_index() {
                    if idx.row > 0 {
                        let idx = idx.row(idx.row - 1);
                        state.set_right_clicked_index(Some(idx), window, cx);
                        state.scroll_to_item(idx, ScrollStrategy::Top, window, cx);
                    }
                } else {
                    let idx = base::IndexPath {
                        section: 0,
                        row: 0,
                        column: 0,
                    };
                    state.set_right_clicked_index(Some(idx), window, cx);
                    state.scroll_to_item(idx, ScrollStrategy::Top, window, cx);
                }
                cx.notify();
            });
        })
        .ok();
}

fn select_item(weak_weltall: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    weak_weltall
        .update(cx, |this, cx| {
            this.file_list.update(cx, |state, cx| {
                let mut xs = state.selected_indices(cx);
                if let Some(idx) = state.right_clicked_index() {
                    if xs.contains(&idx) {
                        xs.retain(|x| *x != idx);
                        state.set_selected_indices(xs, window, cx);
                    } else {
                        xs.push(idx);
                        state.set_selected_indices(xs, window, cx);
                    }
                    cx.notify();
                }
            });
        })
        .ok();
}
fn toggle_search(weak_weltall: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    weak_weltall
        .update(cx, |this, cx| {
            this.show_search = !this.show_search;
            let searchable = this.show_search;
            this.in_dialog = this.show_search;
            if this.show_search {
                this.on_dialog_commit = commit_search;
                this.on_dialog_cancel = abort_search;
            } else {
                this.on_dialog_commit = noop;
                this.on_dialog_cancel = noop;
            }
            this.file_list.update(cx, |state, cx| {
                state.set_searchable(searchable, cx);
                if searchable {
                    state.focus(window, cx);
                } else {
                    state.set_query("", window, cx);
                }
                cx.notify();
            });
            // this.search_state.focus_handle(cx).focus(window, cx);
            // this.search_focus.focus(window, cx);
            cx.notify();
        })
        .ok();
}
fn abort_search(this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    toggle_search(this, window, cx);
}
fn commit_search(this: &WeakEntity<Weltall>, _window: &mut Window, cx: &mut App) {
    this.update(cx, |this, _cx| {
        this.in_dialog = false;
    })
    .ok();
}
fn show_help(_this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    window.open_dialog(cx, move |dialog, _, _| {
        dialog.child(
            div().flex().flex_row().size_full().gap_4().child(
                div()
                    .flex_1()
                    .gap_2()
                    .w_0()
                    .child("Navigation")
                    .child(
                        h_flex()
                            .gap_2()
                            .text_sm()
                            .child(Kbd::new(Keystroke {
                                modifiers: Modifiers::default(),
                                key: "h".to_string(),
                                key_char: None,
                            }))
                            .child(Kbd::new(Keystroke {
                                modifiers: Modifiers::default(),
                                key: "j".to_string(),
                                key_char: None,
                            }))
                            .child(Kbd::new(Keystroke {
                                modifiers: Modifiers::default(),
                                key: "k".to_string(),
                                key_char: None,
                            }))
                            .child(Kbd::new(Keystroke {
                                modifiers: Modifiers::default(),
                                key: "l".to_string(),
                                key_char: None,
                            }))
                            .child("left,down,up,right"),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .text_sm()
                            .child(Kbd::new(Keystroke {
                                modifiers: Modifiers::default(),
                                key: "enter".to_string(),
                                key_char: None,
                            }))
                            .child("Open file"),
                    ),
            ), // .child(div()
               //    .flex_1()
               //    .w_0()
               //    .child("Right column")),
        )
    });
    // weak_weltall.update(cx, |this, cx| {
    // }).ok();
}
fn quit(_this: &WeakEntity<Weltall>, _window: &mut Window, cx: &mut App) {
    cx.quit();
    // weak_weltall.update(cx, |this, cx| {
    // }).ok();
}
fn add_file(this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    this.update(cx, |this, cx| {
        let file_state = this.new_file_state.clone();
        this.in_dialog = true;
        this.on_dialog_commit = commit_new_file;
        this.on_dialog_cancel = cancel_new_file;
        window.open_dialog(cx, move |dialog, _, _| {
            dialog.child(
                v_flex()
                    .gap_2()
                    .child("Create empty file")
                    .child(Input::new(&file_state))
                    .child(
                        h_flex()
                            .text_xs()
                            .child("Press ")
                            .child(Kbd::new(Keystroke {
                                modifiers: Modifiers::default(),
                                key: "enter".to_string(),
                                key_char: None,
                            }))
                            .child(" to commit")
                            .child(Kbd::new(Keystroke {
                                modifiers: Modifiers::default(),
                                key: "escape".to_string(),
                                key_char: None,
                            }))
                            .child(" to close."),
                    ),
            )
        });
    })
    .ok();
}
fn add_directory(this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    this.update(cx, |this, cx| {
        let file_state = this.new_file_state.clone();
        this.in_dialog = true;
        this.on_dialog_commit = commit_new_dir;
        this.on_dialog_cancel = cancel_new_dir;
        window.open_dialog(cx, move |dialog, _, _| {
            dialog.child(
                v_flex()
                    .gap_2()
                    .child("Create new directory")
                    .child(Input::new(&file_state))
                    .child(
                        h_flex()
                            .text_xs()
                            .child("Press ")
                            .child(Kbd::new(Keystroke {
                                modifiers: Modifiers::default(),
                                key: "enter".to_string(),
                                key_char: None,
                            }))
                            .child(" to commit")
                            .child(Kbd::new(Keystroke {
                                modifiers: Modifiers::default(),
                                key: "escape".to_string(),
                                key_char: None,
                            }))
                            .child(" to close."),
                    ),
            )
        });
    })
    .ok();
}
fn commit_new_file(this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    window.close_all_dialogs(cx);
    this.update(cx, |this, cx| {
        this.in_dialog = false;
        let text = this
            .new_file_state
            .read_with(cx, |state, _| state.text().to_string());
        this.new_file_state.update(cx, |state, cx| {
            state.clean(window, cx);
        });
        if text.is_empty() {
            return;
        }
        let current_path = this.current_directory().join(text);
        let res = File::create_new(current_path);
        match res {
            Ok(_) => window.push_notification("file created", cx),
            Err(_) => {
                window.push_notification((NotificationType::Error, "Failed to create file."), cx)
            }
        }
    })
    .ok();
    refresh_file_list(this, window, cx);
}
fn cancel_new_file(this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    window.close_all_dialogs(cx);
    this.update(cx, |this, cx| {
        this.in_dialog = false;
        this.new_file_state.update(cx, |state, cx| {
            state.clean(window, cx);
        });
    })
    .ok();
}

fn commit_new_dir(this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    window.close_all_dialogs(cx);
    this.update(cx, |this, cx| {
        this.in_dialog = false;
        let text = this
            .new_file_state
            .read_with(cx, |state, _| state.text().to_string());
        this.new_file_state.update(cx, |state, cx| {
            state.clean(window, cx);
        });
        if text.is_empty() {
            return;
        }
        let current_path = this.current_directory().join(text);
        let res = std::fs::create_dir(current_path);
        match res {
            Ok(_) => window.push_notification("directory created", cx),
            Err(_) => window
                .push_notification((NotificationType::Error, "Failed to create directory."), cx),
        }
        // File::create_new(current_path).expect("success");
    })
    .ok();
    refresh_file_list(this, window, cx);
}
fn cancel_new_dir(this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    window.close_all_dialogs(cx);
    this.update(cx, |this, cx| {
        this.in_dialog = false;
        this.new_file_state.update(cx, |state, cx| {
            state.clean(window, cx);
        });
    })
    .ok();
}

fn rename_file(this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    this.update(cx, |this, cx| {
        let maybe_ix = this.file_list.read_with(cx, |state, _| {
            state
                .right_clicked_index()
                .map(|ix| (ix.row, state.delegate().matched_items[ix.row].name.clone()))
        });
        let Some((ix, current_name)) = maybe_ix else {
            return;
        };
        this.new_file_state.update(cx, |entity, cx| {
            entity.insert(current_name.clone(), window, cx);
        });
        let file_state = this.new_file_state.clone();
        this.in_dialog = true;
        this.on_dialog_commit = commit_rename_file;
        this.on_dialog_cancel = cancel_rename_file;
        window.open_dialog(cx, move |dialog, _, _| {
            dialog.child(
                v_flex()
                    .gap_2()
                    .child("Rename ".to_string() + &current_name)
                    .child(Input::new(&file_state))
                    .child(
                        h_flex()
                            .text_xs()
                            .child("Press ")
                            .child(Kbd::new(Keystroke {
                                modifiers: Modifiers::default(),
                                key: "enter".to_string(),
                                key_char: None,
                            }))
                            .child(" to commit")
                            .child(Kbd::new(Keystroke {
                                modifiers: Modifiers::default(),
                                key: "escape".to_string(),
                                key_char: None,
                            }))
                            .child(" to close."),
                    ),
            )
        });
    })
    .ok();
}

fn commit_rename_file(this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    window.close_all_dialogs(cx);
    this.update(cx, |this, cx| {
        this.in_dialog = false;
        let maybe_ix = this.file_list.read_with(cx, |state, _| {
            state
                .right_clicked_index()
                .map(|ix| (ix.row, state.delegate().matched_items[ix.row].name.clone()))
        });
        let Some((_, current_name)) = maybe_ix else {
            return;
        };
        let text = this
            .new_file_state
            .read_with(cx, |state, _| state.text().to_string());
        this.new_file_state.update(cx, |state, cx| {
            state.clean(window, cx);
        });
        if text.is_empty() {
            return;
        }
        let current_path = this.current_directory().join(current_name);
        let new_path = this.current_directory().join(text);

        let res = std::fs::rename(current_path, new_path);
        match res {
            Ok(_) => window.push_notification("file renamed", cx),
            Err(_) => {
                window.push_notification((NotificationType::Error, "Failed to rename file."), cx)
            }
        }
    })
    .ok();
    refresh_file_list(this, window, cx);
}
fn cancel_rename_file(this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    window.close_all_dialogs(cx);
    this.update(cx, |this, cx| {
        this.in_dialog = false;
        this.new_file_state.update(cx, |state, cx| {
            state.clean(window, cx);
        });
    })
    .ok();
}
fn delete_file(this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    this.update(cx, |this, cx| {
        let selected = this.file_list.read_with(cx, |state, _| {
            let mut selected = state.selected_indices(cx);
            if selected.is_empty() {
                let ix = state.right_clicked_index();
                if let Some(ix) = ix {
                    selected.push(ix);
                }
            }
            selected
                .iter()
                .map(|ix| state.delegate().matched_items[ix.row].name.clone())
                .collect::<Vec<_>>()
        });
        if selected.is_empty() {
            return;
        };
        // this.new_file_state.update(cx, |entity, cx| {
        //     entity.insert(current_name.clone(), window, cx);
        // });
        // let file_state = this.new_file_state.clone();
        this.in_dialog = true;
        this.on_dialog_commit = commit_delete_file;
        this.on_dialog_cancel = cancel_dialog;
        window.open_dialog(cx, move |dialog, _, _| {
            let msg = if selected.len() == 1 {
                format!("Delete '{}' ?", selected[0])
            } else {
                format!("Delete {} files?", selected.len())
            };
            dialog.child(
                v_flex().gap_2().child(msg).child(
                    h_flex()
                        .text_xs()
                        .child("Press ")
                        .child(Kbd::new(Keystroke {
                            modifiers: Modifiers::default(),
                            key: "enter".to_string(),
                            key_char: None,
                        }))
                        .child(" to commit")
                        .child(Kbd::new(Keystroke {
                            modifiers: Modifiers::default(),
                            key: "escape".to_string(),
                            key_char: None,
                        }))
                        .child(" to close."),
                ),
            )
        });
    })
    .ok();
}

fn commit_delete_file(this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    window.close_all_dialogs(cx);
    this.update(cx, |this, cx| {
        this.in_dialog = false;
        // let maybe_ix = this.file_list.read_with(cx, |state, _| {
        //     state
        //         .right_clicked_index()
        //         .map(|ix| (ix.row, state.delegate().matched_items[ix.row].name.clone()))
        // });
        // let Some((_, current_name)) = maybe_ix else {
        //    return;
        // };
        let selected = this.file_list.read_with(cx, |state, _| {
            let mut selected = state.selected_indices(cx);
            if selected.is_empty() {
                let ix = state.right_clicked_index();
                if let Some(ix) = ix {
                    selected.push(ix);
                }
            }
            selected
                .iter()
                .map(|ix| state.delegate().matched_items[ix.row].name.clone())
                .collect::<Vec<_>>()
        });
        // let text = this
        //     .new_file_state
        //     .read_with(cx, |state, _| state.text().to_string());
        // this.new_file_state.update(cx, |state, cx| {
        //     state.clean(window, cx);
        // });
        // if text.is_empty() {
        //     return;
        // }
        for current_name in selected {
            let current_path = this.current_directory().join(current_name);

            let res = if current_path.is_dir() {
                std::fs::remove_dir_all(current_path)
            } else {
                std::fs::remove_file(current_path)
            };

            match res {
                Ok(_) => {}
                Err(_) => window
                    .push_notification((NotificationType::Error, "Failed to remove file."), cx),
            }
        }
        window.push_notification("file(s) removed", cx);
    })
    .ok();
    refresh_file_list(this, window, cx);
}

fn cancel_dialog(this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    window.close_all_dialogs(cx);
    this.update(cx, |this, cx| {
        this.in_dialog = false;
        this.new_file_state.update(cx, |state, cx| {
            state.clean(window, cx);
        });
    })
    .ok();
}

// fn refresh_parent_dir_list_strong(this: &Weltall, window: &mut Window, cx: &mut App) {
//                 let parent_directory = this.current_directory().clone();
//                 this.current_directory_mut().push(dir.name);
//                 let current_path = this.current_directory().clone();
//                 cx.spawn_in(window, async move |_this, cx| {
//                     // let mut parent_directory = current_path.clone();
//                     let xs = get_parent_entries(&parent_directory);
//                     parent_directory_list.update(cx, |state, cx| {
//                         state.delegate_mut().items = xs;
//                         cx.notify();
//                     });
//                     let xs = get_file_items(&current_path);
//                     file_list
//                         .update_in(cx, |state, window, cx| {
//                             state.delegate_mut()._items = xs;
//                             state.delegate_mut().clone_items();
//                             state.set_right_clicked_index(None, window, cx);
//                             cx.notify();
//                         })
//                         .ok();
//                 })
//                 .detach();
// }
fn refresh_file_and_parent_list(this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    this
        .update(cx, |this, cx| {
    let file_list = this.file_list.clone();
    let parent_directory_list = this.parent_directory_list.clone();

    let current_path = this.current_directory().clone();
    let mut parent_directory = this.current_directory().clone();
    parent_directory.pop();
    file_list.update(cx, |state, cx| {
        state.set_right_clicked_index(None, window, cx);
    });
    cx.spawn(async move |this, cx| {
        let xs = get_parent_entries(&parent_directory);
        parent_directory_list.update(cx, |state, cx| {
            state.delegate_mut().items = xs;
            cx.notify();
        });
                    let xs = this.read_with(cx, |this, _cx| {
                       get_file_items(&current_path, &this.mime_db)
                    }).expect("Ok");
        // let xs = get_file_items(&current_path, &this.mime_db);
        file_list.update(cx, |state, cx| {
            state.delegate_mut()._items = xs;
            state.delegate_mut().clone_items();
            cx.notify();
        })
    })
    .detach();
        });
}
fn refresh_file_list(weak_weltall: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    weak_weltall
        .update(cx, |this, cx| {
            let file_list = this.file_list.clone();

            let current_path = this.current_directory().clone();
            cx.spawn_in(window, async move |this, cx| {
                    let xs = this.read_with(cx, |this, _cx| {
                       get_file_items(&current_path, &this.mime_db)
                    }).expect("Ok");
                // let xs = get_file_items(&current_path);
                file_list
                    .update_in(cx, |state, window, cx| {
                        state.delegate_mut()._items = xs;
                        state.delegate_mut().clone_items();
                        state.set_right_clicked_index(None, window, cx);
                        cx.notify();
                    })
                    .ok();
            })
            .detach();
        })
        .ok();
}
fn noop(_this: &WeakEntity<Weltall>, _window: &mut Window, _cx: &mut App) {}
fn yank_file(this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    this.update(cx, |this, cx| {
        let selected = this.file_list.read_with(cx, |state, _| {
            let mut selected = state.selected_indices(cx);
            if selected.is_empty() {
                let ix = state.right_clicked_index();
                if let Some(ix) = ix {
                    selected.push(ix);
                }
            }
            selected
                .iter()
                .map(|ix| state.delegate().matched_items[ix.row].name.clone())
                .collect::<Vec<_>>()
        });
        let num_files = selected.len();
        if selected.is_empty() {
            window.push_notification("no files to yank", cx);
        } else {
            this.file_list.update(cx, |state, cx| {
                state.set_selected_index(None, window, cx);
            });
            let current_path = this.current_directory();
            let yanked: Vec<_> = selected
                .iter()
                .map(|name| current_path.join(name))
                .collect();
            this.yank_buffer = yanked;
            let msg = format!("{} files yanked!", num_files);
            window.push_notification(msg, cx);
        }
    })
    .ok();
}
fn move_file(this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    this.update(cx, |this, cx| {
        let current_path = this.current_directory();
        for p in &this.yank_buffer {
            let name = p.file_name().expect("some name");
            let dst = current_path.join(name);
            if p == &dst {
                continue;
            }
            let res = std::fs::rename(p, dst);
            match res {
                Ok(_) => {}
                Err(_) => {
                    window.push_notification((NotificationType::Error, "Failed to move file."), cx);
                }
            }
        }

        let msg = format!("{} files moved!", this.yank_buffer.len());
        window.push_notification(msg, cx);

        this.yank_buffer = vec![];
    })
    .ok();
    refresh_file_list(this, window, cx);
}
// TODO: async version
fn copy_file(this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    this.update(cx, |this, cx| {
        let current_path = this.current_directory();

        for p in &this.yank_buffer {
            let name = p.file_name().expect("some name");
            let dst = current_path.join(name);
            if p == &dst {
                continue;
            }
            let res = if p.is_dir() {
                copy_dir_all(p, dst)
            } else {
                std::fs::copy(p, dst).map(|_| {})
            };
            match res {
                Ok(_) => {}
                Err(_) => {
                    window.push_notification((NotificationType::Error, "Failed to copy file."), cx);
                }
            }
        }

        let msg = format!("{} files copied!", this.yank_buffer.len());
        window.push_notification(msg, cx);
    })
    .ok();
    refresh_file_list(this, window, cx);
}

fn copy_dir_all(src: impl AsRef<Path>, dst: impl AsRef<Path>) -> std::io::Result<()> {
    fs::create_dir_all(&dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        if ty.is_dir() {
            copy_dir_all(entry.path(), dst.as_ref().join(entry.file_name()))?;
        } else {
            fs::copy(entry.path(), dst.as_ref().join(entry.file_name()))?;
        }
    }
    Ok(())
}

fn go_to_location(this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    this.update(cx, |this, cx| {
        this.new_file_state.update(cx, |entity, cx| {
            entity.clean(window, cx);
        });
        let file_state = this.new_file_state.clone();
        this.in_dialog = true;
        this.on_dialog_commit = commit_go_to_location;
        this.on_dialog_cancel = cancel_dialog;
        window.open_dialog(cx, move |dialog, _, _| {
            dialog.child(
                v_flex()
                    .gap_2()
                    .child("Go to ")
                    .child(Input::new(&file_state))
                    .child(
                        h_flex()
                            .text_xs()
                            .child("Press ")
                            .child(Kbd::new(Keystroke {
                                modifiers: Modifiers::default(),
                                key: "enter".to_string(),
                                key_char: None,
                            }))
                            .child(" to commit")
                            .child(Kbd::new(Keystroke {
                                modifiers: Modifiers::default(),
                                key: "escape".to_string(),
                                key_char: None,
                            }))
                            .child(" to close."),
                    ),
            )
        });
    })
    .ok();
}

fn go_to_zoxide(this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    this.update(cx, |this, cx| {
        this.new_file_state.update(cx, |entity, cx| {
            entity.clean(window, cx);
        });
        let file_state = this.new_file_state.clone();
        this.in_dialog = true;
        this.on_dialog_commit = commit_go_to_zoxide;
        this.on_dialog_cancel = cancel_dialog;
        window.open_dialog(cx, move |dialog, _, _| {
            dialog.child(
                v_flex()
                    .gap_2()
                    .child("Z to ")
                    .child(Input::new(&file_state))
                    .child(
                        h_flex()
                            .text_xs()
                            .child("Press ")
                            .child(Kbd::new(Keystroke {
                                modifiers: Modifiers::default(),
                                key: "enter".to_string(),
                                key_char: None,
                            }))
                            .child(" to commit")
                            .child(Kbd::new(Keystroke {
                                modifiers: Modifiers::default(),
                                key: "escape".to_string(),
                                key_char: None,
                            }))
                            .child(" to close."),
                    ),
            )
        });
    })
    .ok();
}

fn commit_go_to_location(this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    window.close_all_dialogs(cx);
    this.update(cx, |this, cx| {
        this.in_dialog = false;
        let text = this
            .new_file_state
            .read_with(cx, |state, _| state.text().to_string());
        this.new_file_state.update(cx, |state, cx| {
            state.clean(window, cx);
        });
        if text.is_empty() {
            return;
        }

        let path = Path::new(&text);

        if path.is_dir() {
            *this.current_directory_mut() = PathBuf::from(path);
        } else {
            window.push_notification((NotificationType::Error, "Invalid directory"), cx)
        }
    })
    .ok();
    refresh_file_list(this, window, cx);
}

fn commit_go_to_zoxide(this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    window.close_all_dialogs(cx);
    this.update(cx, |this, cx| {
        this.in_dialog = false;
        let text = this
            .new_file_state
            .read_with(cx, |state, _| state.text().to_string());
        this.new_file_state.update(cx, |state, cx| {
            state.clean(window, cx);
        });
        if text.is_empty() {
            return;
        }

        let res = Command::new("zoxide").arg("query").arg(text).output();

        match res {
            Ok(output) => {
                if output.status.success() {
                    let path = String::from_utf8_lossy(&output.stdout);
                    let path = path.trim_end();
                    let path = Path::new(path);
                    if path.is_dir() {
                        *this.current_directory_mut() = PathBuf::from(path);
                    } else {
                        window.push_notification((NotificationType::Error, "Invalid directory"), cx)
                    }
                } else {
                    window.push_notification((NotificationType::Error, "no match found"), cx)
                }
            }
            Err(_) => {
                window.push_notification((NotificationType::Error, "can't execute zoxide"), cx)
            }
        }
    })
    .ok();
    refresh_file_list(this, window, cx);
}

fn copy_path(this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    this.update(cx, |this, cx| {
        let maybe_file = this.file_list.read_with(cx, |state, _| {
            state
                .right_clicked_index()
                .map(|idx| state.delegate().matched_items[idx.row].clone())
        });

        if let Some(fi) = maybe_file {
            let full_path = this.current_directory().join(fi.name);
            let text = full_path.to_str().expect("something");

            let res = Command::new("wl-copy").arg("-o").arg(text).output();
            match res {
                Ok(output) => {
                    if output.status.success() {
                        window.push_notification((NotificationType::Info, "path copied"), cx)
                    } else {
                        window.push_notification(
                            (NotificationType::Error, "error returned by wl-copy"),
                            cx,
                        )
                    }
                }
                Err(_) => {
                    window.push_notification((NotificationType::Error, "can't execute wl-copy"), cx)
                }
            }
        }
    })
    .ok();
}
fn copy_name(this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    this.update(cx, |this, cx| {
        let maybe_file = this.file_list.read_with(cx, |state, _| {
            state
                .right_clicked_index()
                .map(|idx| state.delegate().matched_items[idx.row].clone())
        });

        if let Some(fi) = maybe_file {
            let text = fi.name;

            let res = Command::new("wl-copy").arg("-o").arg(text).output();
            match res {
                Ok(output) => {
                    if output.status.success() {
                        window.push_notification((NotificationType::Info, "name copied"), cx)
                    } else {
                        window.push_notification(
                            (NotificationType::Error, "error returned by wl-copy"),
                            cx,
                        )
                    }
                }
                Err(_) => {
                    window.push_notification((NotificationType::Error, "can't execute wl-copy"), cx)
                }
            }
        }
    })
    .ok();
}

fn scroll_up(this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    this.update(cx, |this, cx| {
        this.file_list.update(cx, |this, cx| {
            let bounds = this.scroll_handle().viewport_bounds().size.height * 0.5;
            // each elem is approx 15px
            let offset = this.scroll_handle().offset().y;
            let total = this.delegate().matched_items.len();
            this.scroll_handle()
                .set_offset(Point::new(Pixels::ZERO, offset + bounds));
            cx.notify();
            // this.scroll_handle().content_size()
            // println!("viewport bounds: {}", bounds);
            // this.scro
        });
    })
    .ok();
}
fn scroll_down(this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    this.update(cx, |this, cx| {
        this.file_list.update(cx, |this, cx| {
            let bounds = this.scroll_handle().viewport_bounds().size.height * 0.5;
            // each elem is approx 15px
            let offset = this.scroll_handle().offset().y;
            let total = this.delegate().matched_items.len();
            this.scroll_handle()
                .set_offset(Point::new(Pixels::ZERO, offset - bounds));
            cx.notify();
            // this.scroll_handle().content_size()
            // println!("viewport bounds: {}", bounds);
            // this.scro
        });
        // let half_height = this.file_list.viewport_bounds().size.height * 0.5;
        // self.list_state.scroll_by(half_height);
    })
    .ok();
}
fn bookmark(key: &String, this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    this.update(cx, |this, cx| {
        this.bookmarks
            .insert(key.clone(), this.current_directory().clone());
    })
    .ok();
}

fn go_to_bookmark(key: &String, this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    this.update(cx, |this, cx| {
        if let Some(path) = this.bookmarks.get(key) {
            *this.current_directory_mut() = path.clone();
            // window.push_notification((NotificationType::Info, "bookmark not found"), cx)
        } else {
            window.push_notification((NotificationType::Error, "bookmark not found"), cx)
        }
    })
    .ok();
            refresh_file_and_parent_list(this, window, cx);
}

fn open_file(this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
    this.update(cx, |this, cx| {
        let maybe_file = this.file_list.read_with(cx, |state, _| {
            state
                .right_clicked_index()
                .map(|idx| state.delegate().matched_items[idx.row].clone())
        });
        if let Some(f) = maybe_file {
            let full_path = this.current_directory().join(f.name);
            let text = full_path.to_str().expect("something");
            let res = Command::new("handlr").arg("open").arg(text).output();

            match res {
                Ok(_) => {}
                Err(_) => {
                    window.push_notification((NotificationType::Error, "can't execute handlr"), cx)
                }
            }
        }
    })
    .ok();
}
// fn go_somewhere(this: &WeakEntity<Weltall>, window: &mut Window, cx: &mut App) {
//     this.update(cx, |this, cx| {
//     }).ok();
// }
