// Sembunyikan jendela konsol di Windows pada build release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    aio_vid_downloader_lib::run()
}
