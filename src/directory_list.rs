use gpui_kit::base::h_flex;
use gpui_kit::component::IconName;
use gpui_kit::*;
use gpui_kit::component::{
    list::{List, ListDelegate, ListItem, ListState},
    IndexPath,
};

pub struct ParentDirEntry {
    pub name: String,
    pub is_dir: bool,
}

pub struct ParentDirListDelegate {
    pub items: Vec<ParentDirEntry>,
    pub selected_index: Option<IndexPath>,
}

impl ListDelegate for ParentDirListDelegate {
    type Item = ListItem;

    fn items_count(&self, _section: usize, _cx: &App) -> usize {
        self.items.len()
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        _window: &mut Window,
        _cx: &mut Context<'_, ListState<Self>>,
    ) -> Option<Self::Item> {
        let entry = self.items.get(ix.row)?;
        let icon = if entry.is_dir {
            IconName::Folder
        } else {
            IconName::File
        };
        Some(ListItem::new(ix)
            .child(
                h_flex()
                    .gap_2()
                    .text_sm()
            .child(icon)
            .child(entry.name.clone()))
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
}
