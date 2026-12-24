use std::rc::Rc;

use gpui_kit::base::{Selectable, h_flex};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{IconName, Sizable};
use gpui_kit::component::{
    IndexPath,
    list::{List, ListDelegate, ListItem, ListState},
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use jiff::{tz::TimeZone, Timestamp};

#[derive(Clone)]
pub struct FileItem {
    pub name: String,
    pub file_type: String,
    pub is_dir: bool,
    pub size: u64,
    pub mod_date: i64, //DateTime
}
#[derive(IntoElement)]
struct FileListItem {
    base: ListItem,
    file_item: Rc<FileItem>,
    selected: bool,
}

impl FileListItem {
    pub fn new(id: impl Into<ElementId>, file_item: Rc<FileItem>, selected: bool) -> Self {
        FileListItem { base: ListItem::new(id).selected(selected), file_item, selected }
    }
}

impl Selectable for FileListItem {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self.base = self.base.selected(selected);
        self
    }

    fn selected_neighbors(mut self, previous: bool, next: bool) -> Self {
        self.base = self.base.selected_neighbors(previous, next);
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

impl RenderOnce for FileListItem {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        self.base
    }
}


pub struct FileListDelegate {
    pub _items: Vec<FileItem>,
    pub matched_items: Vec<FileItem>,
    
    pub selected_index: Option<IndexPath>,
}

impl FileListDelegate {
    pub fn clone_items(&mut self) {
        self.matched_items = self._items.clone();
    }
    fn render_file_size(item: &FileItem) -> String {
        let size = item.size;

        Self::format_bytes(size)
    }
    fn render_file_datetime(item: &FileItem) -> String {
        let ts = Timestamp::new(item.mod_date, 0).expect("ok");
        let zdt = ts.to_zoned_datetime(TimeZone::system());
        format!("{}", zdt.strftime("%Y-%m-%d %H:%M:%S"))
    }
    fn format_bytes(bytes: u64) -> String {
        const UNITS: &[&str] = &["B", "KiB", "MiB", "GiB", "TiB", "PiB"];
        if bytes == 0 {
            return "0 B".to_string();
        }

        let mut size = bytes as f64;
        let mut unit_idx = 0;

        while size >= 1024.0 && unit_idx < UNITS.len() - 1 {
            size /= 1024.0;
            unit_idx += 1;
        }

        if unit_idx == 0 {
            format!("{} {}", bytes, UNITS[0])
        } else {
            format!("{:.2} {}", size, UNITS[unit_idx])
        }
    }
}

impl ListDelegate for FileListDelegate {
    type Item = ListItem;

    fn items_count(&self, _section: usize, _cx: &App) -> usize {
        self.matched_items.len()
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        _window: &mut Window,
        _cx: &mut Context<'_, ListState<Self>>,
    ) -> Option<Self::Item> {
        let item = self.matched_items.get(ix.row)?;
        let icon = if item.is_dir {
            IconName::Folder
        } else {
            IconName::File
        };
                                // let path = "/home/vitalii/.local/share/icons/Win10Sur-dark/mimes/48/application-pdf.svg";
                                // let picture = svg().external_path(path).size_4().text_color(rgb(0xff0000));
        Some(
            ListItem::new(ix).child(
                h_flex()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .gap_2()
                    .text_sm()
                    .child(
                        h_flex()
                            // .child(icon)
                               // .child(picture)
                            .when_else(item.is_dir, |x|x.child(icon), |x| {
                                let base = "/home/vitalii/.local/share/icons/ePapirus/24x24/mimetypes/".to_string();
                                let path = base + &item.file_type + ".svg";
                                let path = std::path::Path::new(&path);
                                // let path = "/home/vitalii/.local/share/icons/Win10Sur-dark/mimes/48/application-pdf.svg";
                                // println!(">> {}", path);
                                let picture = img(path).size_4();
                                x.child(picture)
                            })
                            .gap_2()
                            .max_w(px(450.))
                            .overflow_x_hidden()
                            .flex_nowrap()
                            .child(item.name.clone()),
                    )
                    .when(!item.is_dir, |this| {
                        this.child(
                            h_flex()
                                .text_xs()
                                .gap_5()
                                .items_center()
                                .justify_end()
                                .child(div().w(px(100.)).child(FileListDelegate::render_file_size(item)))
                                .child(FileListDelegate::render_file_datetime(item)),
                        )
                    }),
            ), //                    .suffix(|_, _| {
               //     Button::new("action")
               //         .ghost()
               //         .small()
               //         .icon(IconName::ArrowDown)
               // })
        )
    }

    fn set_selected_index(
        &mut self,
        ix: Option<IndexPath>,
        _window: &mut Window,
        _cx: &mut Context<'_, ListState<Self>>,
    ) {
        self.selected_index = ix;
    }

    fn perform_search(
        &mut self,
        query: &str,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Task<()> {
        self.matched_items.clear();
        for i in &self._items {
            if i.name.contains(query) {
                self.matched_items.push(i.clone()); // maybe better use Rc<item>,...
            }
        }
        // self.prepare(query.to_owned());
        Task::ready(())
    }
}
