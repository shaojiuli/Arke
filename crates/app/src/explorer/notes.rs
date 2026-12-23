use super::{Explorer, details::text_div};
use crate::{
    prefs::Col,
    text_input::{InputEvent, TextInput},
};
use arke_core::Entry;
use gpui::{
    AnyElement, Context, Entity, Focusable, MouseButton, MouseDownEvent, Pixels, Subscription,
    Window, div, prelude::*,
};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    io::{self, Write},
    path::{Path, PathBuf},
};

type Notes = BTreeMap<PathBuf, String>;
thread_local! { static CACHE: RefCell<Option<Notes>> = const { RefCell::new(None) }; }

#[cfg(test)]
fn file() -> io::Result<PathBuf> {
    thread_local! {static TEMP: tempfile::TempDir = tempfile::tempdir().unwrap();}
    Ok(TEMP.with(|dir| dir.path().join("folder-notes.json")))
}
#[cfg(not(test))]
fn file() -> io::Result<PathBuf> {
    crate::settings::default_path()
        .map(|p| p.with_file_name("folder-notes.json"))
        .ok_or_else(|| io::Error::other("找不到配置目录"))
}
fn load(path: &Path) -> io::Result<Notes> {
    match std::fs::read(path) {
        Ok(data) => Ok(serde_json::from_slice(&data)?),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Notes::new()),
        Err(e) => Err(e),
    }
}
fn save(path: &Path, key: PathBuf, value: &str) -> io::Result<Notes> {
    let parent = path.parent().ok_or_else(|| io::Error::other("无效目录"))?;
    std::fs::create_dir_all(parent)?;
    let lock = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path.with_extension("lock"))?;
    lock.try_lock().map_err(io::Error::other)?;
    let mut data = load(path)?;
    if value.trim().is_empty() {
        data.remove(&key);
    } else {
        data.insert(key, value.trim().to_string());
    }
    let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
    tmp.write_all(&serde_json::to_vec_pretty(&data)?)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path).map_err(|e| e.error)?;
    Ok(data)
}
thread_local! { static REVISION: std::cell::Cell<u64> = const { std::cell::Cell::new(0) }; }

pub(super) fn revision() -> u64 {
    REVISION.get()
}

pub(super) fn snapshot(dir: &Path) -> std::collections::HashMap<String, String> {
    CACHE.with_borrow_mut(|cache| {
        cache
            .get_or_insert_with(|| file().and_then(|p| load(&p)).unwrap_or_default())
            .iter()
            .filter(|(key, _)| key.parent() == Some(dir))
            .filter_map(|(key, text)| Some((key.file_name()?.to_str()?.to_owned(), text.clone())))
            .collect()
    })
}

fn lookup(key: &Path) -> String {
    CACHE.with_borrow_mut(|cache| {
        cache
            .get_or_insert_with(|| file().and_then(|p| load(&p)).unwrap_or_default())
            .get(key)
            .cloned()
            .unwrap_or_default()
    })
}

pub(super) struct Edit {
    key: PathBuf,
    input: Entity<TextInput>,
    _subscriptions: [Subscription; 2],
}
impl Explorer {
    pub(super) fn notes_first(&self) -> bool {
        self.resort.note_folder.is_some()
            && self.resort.note_folder.as_deref() == self.current_path()
    }

    pub(super) fn toggle_notes_first(&mut self, cx: &mut Context<Self>) {
        self.resort.note_folder = if self.notes_first() {
            None
        } else {
            self.current_path().map(Path::to_path_buf)
        };
        self.ensure_sorted(cx);
        cx.notify();
    }

    #[cfg(test)]
    pub(crate) fn seed_notes(&self, values: &[(&str, &str)], cx: &mut Context<Self>) {
        let dir = self.current_path().unwrap();
        CACHE.with_borrow_mut(|c| {
            *c = Some(
                values
                    .iter()
                    .map(|(name, text)| (dir.join(name), text.to_string()))
                    .collect(),
            )
        });
        REVISION.set(REVISION.get() + 1);
        cx.notify();
    }

    fn note_key(&self, entry: &Entry) -> Option<PathBuf> {
        if !entry.is_dir_like() {
            return None;
        }
        Some(self.current_path()?.join(&*entry.name))
    }
    pub(crate) fn note_text(&self, entry: &Entry) -> String {
        self.note_key(entry).map_or_default(|p| lookup(&p))
    }
    pub(super) fn note_cell(
        &self,
        entry: &Entry,
        ix: usize,
        width: Pixels,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(key) = self.note_key(entry) else {
            return text_div(Col::Note, width, "").into_any_element();
        };
        if let Some(edit) = &self.note_edit
            && edit.key == key
        {
            return div()
                .w(width)
                .flex_none()
                .overflow_hidden()
                .child(edit.input.clone())
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .into_any_element();
        }
        let value = lookup(&key);
        text_div(
            Col::Note,
            width,
            if value.is_empty() {
                "＋".to_string()
            } else {
                value
            },
        )
        .id(("folder-note", ix))
        .cursor_text()
        .debug_selector(|| "folder-note-cell".to_string())
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                cx.stop_propagation();
                if event.click_count == 1 {
                    this.start_note(key.clone(), window, cx);
                }
            }),
        )
        .into_any_element()
    }
    fn start_note(&mut self, key: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        if !self.finish_note(true, cx) {
            return;
        }
        let input = cx.new(|cx| {
            let mut input = TextInput::new("输入备注", cx);
            input.set_text(lookup(&key), cx);
            input
        });
        let focus = input.read(cx).focus_handle(cx);
        let subscriptions = [
            cx.subscribe_in(&input, window, |this, _, event: &InputEvent, window, cx| {
                if !matches!(event, InputEvent::Changed)
                    && this.finish_note(matches!(event, InputEvent::Confirm), cx)
                {
                    window.focus(&this.list_focus, cx);
                }
            }),
            cx.on_blur(&focus, window, |this, _, cx| {
                this.finish_note(true, cx);
            }),
        ];
        self.note_edit = Some(Edit {
            key,
            input,
            _subscriptions: subscriptions,
        });
        window.focus(&focus, cx);
        cx.notify();
    }
    fn finish_note(&mut self, commit: bool, cx: &mut Context<Self>) -> bool {
        let Some(edit) = self.note_edit.take() else {
            return true;
        };
        let text = edit.input.read(cx).text().to_owned();
        if commit && text != lookup(&edit.key) {
            match file().and_then(|p| save(&p, edit.key.clone(), &text)) {
                Ok(notes) => {
                    CACHE.with_borrow_mut(|c| *c = Some(notes));
                    REVISION.set(REVISION.get().wrapping_add(1));
                    if self.notes_first() {
                        self.ensure_sorted(cx);
                    }
                }
                Err(e) => {
                    self.error = Some(format!("备注保存失败：{e}"));
                    self.note_edit = Some(edit);
                    cx.notify();
                    return false;
                }
            }
        }
        cx.notify();
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn folder_notes_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("notes.json");
        let a = PathBuf::from("E:/论文/数据");
        let b = PathBuf::from("E:/实验/数据");
        save(&p, a.clone(), "眼底病变").unwrap();
        save(&p, b.clone(), "模型").unwrap();
        assert_eq!(load(&p).unwrap()[&a], "眼底病变");
        save(&p, a.clone(), "").unwrap();
        let data = load(&p).unwrap();
        assert!(!data.contains_key(&a));
        assert_eq!(data[&b], "模型");
        std::fs::write(&p, "bad").unwrap();
        assert!(save(&p, b, "test").is_err());
        assert_eq!(std::fs::read(&p).unwrap(), b"bad");
    }
}
