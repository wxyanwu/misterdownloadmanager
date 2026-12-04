//! The desktop menu bar uses AppKit and routes its actions to the same commands as the window.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use objc2::rc::Retained;
use objc2::runtime::{ProtocolObject, Sel};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSApplication, NSEventModifierFlags as Flags, NSMenu, NSMenuDelegate, NSMenuItem,
};
use objc2_foundation::{NSObject, NSObjectProtocol, NSString};

use super::{App, Cmd};
use crate::chrome::{self, MenuEntry};
use crate::i18n::{t, tc};

const MENUS: [&str; 5] = ["File", "Edit", "View", "Downloads", "Help"];
const ABOUT: isize = -1;
const SETTINGS: isize = -2;
const QUIT: isize = -3;

struct Group {
    menu: Retained<NSMenu>,
    entries: Vec<MenuEntry<Cmd>>,
    commands: Vec<Cmd>,
    language: &'static str,
}

struct State {
    app: Weak<RefCell<App>>,
    ctx: egui::Context,
    groups: RefCell<Vec<Group>>,
    titles: RefCell<Vec<(Retained<NSMenuItem>, &'static str)>>,
    language: std::cell::Cell<&'static str>,
    pending: RefCell<Vec<Cmd>>,
}

thread_local! {
    // AppKit's NSMenu delegate and NSMenuItem targets are weak references.
    static HANDLER: RefCell<Option<Retained<MenuHandler>>> = const { RefCell::new(None) };
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements and this object lives on the main thread.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "MDMMainMenuHandler"]
    #[ivars = State]
    struct MenuHandler;

    impl MenuHandler {
        #[unsafe(method(runDownloadCommand:))]
        fn run_command(&self, sender: &NSMenuItem) {
            let tag = sender.tag();
            let command = match tag {
                ABOUT => Some(Cmd::About),
                SETTINGS => Some(Cmd::Options),
                QUIT => Some(Cmd::Exit),
                ..=-1 => None,
                _ => {
                    let tag = tag as usize;
                    self.ivars().groups.try_borrow().ok()
                        .and_then(|groups| groups[tag % MENUS.len()].commands.get(tag / MENUS.len()).copied())
                }
            };
            if let Some(command) = command {
                self.ivars().pending.borrow_mut().push(command);
                self.ivars().ctx.request_repaint_of(egui::ViewportId::ROOT);
            }
        }
    }

    unsafe impl NSObjectProtocol for MenuHandler {}

    unsafe impl NSMenuDelegate for MenuHandler {
        #[allow(non_snake_case)]
        #[unsafe(method(menuNeedsUpdate:))]
        fn menuNeedsUpdate(&self, menu: &NSMenu) {
            self.refresh(menu);
        }
    }
);

#[allow(unsafe_code)]
pub(crate) fn install(app: &Rc<RefCell<App>>, ctx: &egui::Context) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let native = NSApplication::sharedApplication(mtm);
    // Winit has already provided the app menu, including the system Services and Hide actions.
    let Some(bar) = native.mainMenu() else { return };
    let Some(app_menu) = bar.itemAtIndex(0).and_then(|item| item.submenu()) else {
        return;
    };
    let groups: Vec<_> = MENUS
        .iter()
        .map(|title| Group {
            menu: NSMenu::initWithTitle(mtm.alloc(), &NSString::from_str(t(title))),
            entries: Vec::new(),
            commands: Vec::new(),
            language: "",
        })
        .collect();
    let handler = mtm.alloc::<MenuHandler>().set_ivars(State {
        app: Rc::downgrade(app),
        ctx: ctx.clone(),
        groups: RefCell::new(groups),
        titles: RefCell::new(Vec::new()),
        language: std::cell::Cell::new(""),
        pending: RefCell::new(Vec::new()),
    });
    // SAFETY: the allocated handler is initialized using NSObject's initializer.
    let handler: Retained<MenuHandler> = unsafe { msg_send![super(handler), init] };
    if app_menu.numberOfItems() > 0 {
        app_menu.removeItemAtIndex(0);
    }
    let about = handler.item("", ABOUT, "", Flags::empty());
    app_menu.insertItem_atIndex(&about, 0);
    handler.title(about, crate::i18n::mark("About Mister Download Manager"));
    let settings = handler.item("", SETTINGS, ",", Flags::Command);
    app_menu.insertItem_atIndex(&settings, 2);
    handler.title(settings, crate::i18n::mark("Settings…"));
    if let Some(quit) = app_menu.itemAtIndex(app_menu.numberOfItems() - 1) {
        handler.bind(&quit, QUIT);
        handler.title(quit, crate::i18n::mark("Quit {app}"));
    }
    for item in app_menu.itemArray().iter() {
        let title = match item.action() {
            Some(action) if action == sel!(hide:) => crate::i18n::mark("Hide {app}"),
            Some(action) if action == sel!(hideOtherApplications:) => {
                crate::i18n::mark("Hide Others")
            }
            Some(action) if action == sel!(unhideAllApplications:) => crate::i18n::mark("Show All"),
            _ if item.title().to_string() == "Services" => crate::i18n::mark("Services"),
            _ => continue,
        };
        handler.title(item, title);
    }

    let windows = NSMenu::initWithTitle(mtm.alloc(), &NSString::from_str(t("Window")));
    let minimize = menu_item(mtm, "", Some(sel!(performMiniaturize:)), "m");
    let zoom = menu_item(mtm, "", Some(sel!(performZoom:)), "");
    windows.addItem(&minimize);
    windows.addItem(&zoom);
    handler.title(minimize, crate::i18n::mark("Minimize"));
    handler.title(zoom, crate::i18n::mark("Zoom"));
    windows.addItem(&NSMenuItem::separatorItem(mtm));
    let front = menu_item(mtm, "", Some(sel!(arrangeInFront:)), "");
    windows.addItem(&front);
    handler.title(front, crate::i18n::mark("Bring All to Front"));
    native.setWindowsMenu(Some(&windows));
    for (i, title) in MENUS.iter().enumerate() {
        let menu = handler.ivars().groups.borrow()[i].menu.clone();
        menu.setAutoenablesItems(false);
        handler.refresh(&menu);
        menu.setDelegate(Some(ProtocolObject::from_ref(&*handler)));
        if *title == "Help" {
            handler.title(add_group(mtm, &bar, &windows), crate::i18n::mark("Window"));
            native.setHelpMenu(Some(&menu));
        }
        handler.title(add_group(mtm, &bar, &menu), title);
    }
    handler.sync_language();
    HANDLER.with(|slot| slot.replace(Some(handler)));
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("mac-app-menu"), true));
}

pub(super) fn take_commands() -> Vec<Cmd> {
    HANDLER.with(|slot| {
        slot.borrow().as_ref().map_or_else(Vec::new, |handler| {
            std::mem::take(&mut *handler.ivars().pending.borrow_mut())
        })
    })
}

pub(super) fn sync_language() {
    HANDLER.with(|slot| {
        if let Some(handler) = slot.borrow().as_ref() {
            handler.sync_language();
        }
    });
}

fn add_group(mtm: MainThreadMarker, root: &NSMenu, menu: &NSMenu) -> Retained<NSMenuItem> {
    let item = menu_item(mtm, "", None, "");
    root.addItem(&item);
    item.setSubmenu(Some(menu));
    item
}

#[allow(unsafe_code)]
fn menu_item(
    mtm: MainThreadMarker,
    title: &str,
    action: Option<Sel>,
    key: &str,
) -> Retained<NSMenuItem> {
    // SAFETY: selectors here are standard NSResponder/NSApplication actions or take NSMenuItem.
    unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            mtm.alloc(),
            &NSString::from_str(title),
            action,
            &NSString::from_str(key),
        )
    }
}

impl MenuHandler {
    fn title(&self, item: Retained<NSMenuItem>, label: &'static str) {
        self.ivars().titles.borrow_mut().push((item, label));
    }

    fn sync_language(&self) {
        let language = crate::i18n::code();
        if self.ivars().language.replace(language) == language {
            return;
        }
        for (item, label) in self.ivars().titles.borrow().iter() {
            let title = crate::i18n::fmt(t(label), &[("app", "Mister Download Manager")]);
            let title = NSString::from_str(&title);
            item.setTitle(&title);
            if let Some(menu) = item.submenu() {
                menu.setTitle(&title);
            }
        }
    }

    #[allow(unsafe_code)]
    fn bind(&self, item: &NSMenuItem, tag: isize) {
        // SAFETY: self is retained on the main thread and the action takes an NSMenuItem sender.
        unsafe {
            item.setTarget(Some(self.as_ref()));
            item.setAction(Some(sel!(runDownloadCommand:)));
        }
        item.setTag(tag);
    }

    fn item(&self, title: &str, tag: isize, key: &str, flags: Flags) -> Retained<NSMenuItem> {
        let item = menu_item(self.mtm(), title, None, key);
        self.bind(&item, tag);
        item.setKeyEquivalentModifierMask(flags);
        item
    }

    fn refresh(&self, menu: &NSMenu) {
        let Some(app) = self.ivars().app.upgrade() else {
            return;
        };
        let Ok(app) = app.try_borrow() else { return };
        let Ok(mut groups) = self.ivars().groups.try_borrow_mut() else {
            return;
        };
        let Some(index) = groups.iter().position(|g| std::ptr::eq(&*g.menu, menu)) else {
            return;
        };
        let entries = entries(&app, index);
        let g = &mut groups[index];
        let language = crate::i18n::code();
        if entries != g.entries || language != g.language {
            menu.removeAllItems();
            g.commands.clear();
            self.fill(menu, &entries, &mut g.commands, index);
            if index == 0 {
                menu.addItem(&NSMenuItem::separatorItem(self.mtm()));
                menu.addItem(&menu_item(
                    self.mtm(),
                    t("Close"),
                    Some(sel!(performClose:)),
                    "w",
                ));
            }
            g.entries = entries;
            g.language = language;
        }
    }

    fn fill(
        &self,
        menu: &NSMenu,
        entries: &[MenuEntry<Cmd>],
        commands: &mut Vec<Cmd>,
        group: usize,
    ) {
        for entry in entries {
            let item = match entry {
                MenuEntry::Item(label, cmd, enabled, checked)
                | MenuEntry::Radio(label, cmd, enabled, checked) => {
                    let title = chrome::mac_menu_label(tc("menu", label));
                    let (key, flags) = shortcut(*cmd);
                    let tag = (commands.len() * MENUS.len() + group) as isize;
                    commands.push(*cmd);
                    let item = self.item(&title, tag, key, flags);
                    item.setEnabled(*enabled);
                    item.setState(isize::from(*checked));
                    item
                }
                MenuEntry::Sub(label, enabled, entries) => {
                    let title = chrome::mac_menu_label(tc("menu", label));
                    let submenu =
                        NSMenu::initWithTitle(self.mtm().alloc(), &NSString::from_str(&title));
                    submenu.setAutoenablesItems(false);
                    self.fill(&submenu, entries, commands, group);
                    let item = menu_item(self.mtm(), &title, None, "");
                    item.setSubmenu(Some(&submenu));
                    item.setEnabled(*enabled);
                    item
                }
                MenuEntry::Sep => NSMenuItem::separatorItem(self.mtm()),
            };
            menu.addItem(&item);
        }
    }
}

fn shortcut(cmd: Cmd) -> (&'static str, Flags) {
    match cmd {
        Cmd::AddUrl => ("n", Flags::Command),
        Cmd::OpenTorrentFile => ("o", Flags::Command),
        Cmd::BatchClipboard => ("b", Flags::Command),
        Cmd::Find => ("f", Flags::Command),
        Cmd::FindNext => ("g", Flags::Command),
        Cmd::ToggleCategories => ("s", Flags::Command | Flags::Option),
        Cmd::TogglePreview => ("p", Flags::Command | Flags::Shift),
        _ => ("", Flags::empty()),
    }
}

fn entries(app: &App, index: usize) -> Vec<MenuEntry<Cmd>> {
    use MenuEntry::{Item as I, Sep, Sub};
    let picked = app.selected_item().is_some();
    let entries = match index {
        0 => {
            let mut file = app.menu_entries(0);
            file.retain(|entry| !matches!(entry, I(_, Cmd::Exit, ..)));
            file.extend([
                I("Open", Cmd::Open, picked, false),
                I("Open folder", Cmd::OpenFolder, picked, false),
                I("Move / Rename...", Cmd::MoveRename, picked, false),
                I("Properties", Cmd::Properties, picked, false),
            ]);
            file
        }
        1 => vec![
            I(
                "Select all",
                Cmd::SelectAll,
                !app.shown_ids().is_empty(),
                false,
            ),
            Sep,
            I("Find", Cmd::Find, true, false),
            I("Find Next", Cmd::FindNext, true, false),
        ],
        2 => {
            let mut view = app.menu_entries(3);
            view.retain(|entry| {
                !matches!(entry, Sub(_, false, children) if children.is_empty())
                    && !(crate::theme::current().id == "macos"
                        && matches!(entry, I(_, Cmd::ToggleDarkMode | Cmd::ToggleAlwaysDark, ..)))
            });
            view
        }
        3 => {
            let mut downloads = app.menu_entries(1);
            downloads.push(Sep);
            downloads.extend(app.menu_entries(2).into_iter().filter(|entry| {
                !matches!(
                    entry,
                    I(
                        _,
                        Cmd::Find | Cmd::FindNext | Cmd::SelectAll | Cmd::Options,
                        ..
                    )
                )
            }));
            downloads
        }
        _ => app
            .menu_entries(4)
            .into_iter()
            .filter(|entry| !matches!(entry, I(_, Cmd::About, ..)))
            .collect(),
    };
    let mut grouped = Vec::new();
    for item in entries {
        if !matches!(item, Sep) || grouped.last().is_some_and(|last| !matches!(last, Sep)) {
            grouped.push(item);
        }
    }
    if matches!(grouped.last(), Some(Sep)) {
        grouped.pop();
    }
    grouped
}
