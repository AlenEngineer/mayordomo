//! One window on the web app's dev server, for the developer to try the app
//! in. It loads the dev server's own address rather than bundled pages, so
//! the window, the pages and `/api` share one origin: the sign-in redirect
//! and the session cookie work as in a browser, unchanged. Nothing in the
//! page talks to Tauri.

use tauri::{WebviewUrl, WebviewWindowBuilder};

fn main() {
    let url = std::env::var("MAYORDOMO_URL").unwrap_or_else(|_| "http://localhost:5173".to_owned());
    let url = url.parse().unwrap_or_else(|e| panic!("MAYORDOMO_URL {url:?} is not a URL: {e}"));
    tauri::Builder::default()
        .setup(move |app| {
            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
                .title("Mayordomo")
                .inner_size(1280.0, 860.0)
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("the window opens");
}
