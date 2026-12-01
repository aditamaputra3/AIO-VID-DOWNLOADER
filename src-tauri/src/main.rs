// Sembunyikan jendela konsol di Windows pada build release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    ytdlp_downloader_lib::run()
}
