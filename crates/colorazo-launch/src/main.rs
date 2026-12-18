//! `colorazo-launch`: the "PhotoCraft (Colorazo linked)" shortcut (BUILD_PLAN §11). All logic lives in
//! the shared `azo_link::launcher`: if a linked PhotoCraft already runs, only Colorazo starts in the
//! tray; otherwise PhotoCraft starts linked, then every installed azo app.
#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    azo_link::launcher::main(&azo_link::COLORAZO, Vec::new());
}
