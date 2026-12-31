//! Explorer may run a nested message loop. Only the result of the shell
//! operation is allowed back into a GPUI update, never the operation itself.
use futures::channel::oneshot;
use gpui::Context;

use crate::{home::Console, i18n::t};

async fn open(target: String) -> bool {
    if std::env::var_os("CM2_NO_OPEN").is_some() {
        crate::startup_log(&format!("Feedback: link não aberto em teste ({} bytes)", target.len()));
        return true;
    }
    let (tx, rx) = oneshot::channel();
    let started = cm_platform::launch::open_external(target, move |ok| { let _ = tx.send(ok); });
    started.is_ok() && rx.await.unwrap_or(false)
}

impl Console {
    /// Ignore a repeated press while Windows is still resolving the default browser.
    /// The user can still dismiss the current card or edit a report.
    pub(crate) fn open_browser(
        &mut self, url: String, cx: &mut Context<Self>,
        finished: impl FnOnce(&mut Self, bool, &mut Context<Self>) + 'static,
    ) {
        if self.opening_browser { return; }
        self.opening_browser = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let opened = open(url).await;
            let _ = this.update(cx, |c, cx| {
                c.opening_browser = false;
                finished(c, opened, cx);
                if !opened {
                    crate::startup_log("Navegador: o Windows não conseguiu abrir o link");
                    c.show_toast(t("Não foi possível abrir o navegador. Verifique o navegador padrão do Windows."), cx);
                }
                cx.notify();
            });
        }).detach();
    }

    pub(crate) fn open_web_page(&mut self, url: String, cx: &mut Context<Self>) {
        self.open_browser(url, cx, |_, _, _| {});
    }

    pub(crate) fn open_logs_folder(&self, cx: &mut Context<Self>) {
        let folder = self.paths.data_dir.to_string_lossy().into_owned();
        cx.spawn(async move |_, _| {
            if !open(folder).await { crate::startup_log("Não foi possível abrir a pasta de registros"); }
        }).detach();
    }

    pub(crate) fn open_windows_settings(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            if !open(cm_platform::fse_win::SETTINGS_URI.into()).await {
                let _ = this.update(cx, |c, cx| c.show_toast(t("Não foi possível abrir os Ajustes do Windows."), cx));
            }
        }).detach();
    }
}
