//! Messages written by the app itself (the interface has its own list in web/i18n.js).

use crate::config::fill;

pub const LANGUAGES: [&str; 2] = ["en", "tr"];

/// (key, English, Turkish)
#[rustfmt::skip]
const MESSAGES: &[(&str, &str, &str)] = &[
    ("ready", "Ready", "Hazır"),
    ("already_running", "Already running.", "Zaten çalışıyor."),
    ("no_accounts", "No active accounts to check.", "İndirilecek aktif hesap yok."),
    ("need_media_type", "Select at least photos or videos.", "Fotoğraf ya da videodan en az biri seçili olmalı."),
    ("started", "Started.", "Başladı."),
    ("stopping", "Stopping…", "Durduruluyor…"),
    ("auto_stopped", "Automatic checks stopped.", "Otomatik kontrol durduruldu."),
    ("checking", "Checking {name}", "{name} kontrol ediliyor"),
    ("new_files_for", "→ {label}: {n} new file(s)", "→ {label}: {n} yeni dosya"),
    ("new_files", "{n} new file(s)", "{n} yeni dosya"),
    ("problems", " · problems: {names}", " · sorun: {names}"),
    ("finished", "Done. {summary}", "Bitti. {summary}"),
    ("stopped_suffix", " (stopped)", " (durduruldu)"),
    ("stopped", "Stopped", "Durduruldu"),
    ("last_check", "Last check {time} · {summary}", "Son kontrol {time} · {summary}"),
    ("run_failed", "Could not run: {e}", "Çalıştırılamadı: {e}"),
    ("scan_error", "Scan error: {e}", "Tarama hatası: {e}"),
    ("ig_not_configured", "Instagram API is not set up: enter a token in Settings → Instagram, or switch the method to 'With cookies'.", "Instagram API ayarlanmamış: Ayarlar → Instagram bölümünden token girin ya da yöntemi 'Çerez ile' yapın."),
    ("ig_no_stories", "Note: the official API does not provide stories; stories skipped.", "Not: Resmi API hikayeleri vermiyor, hikayeler atlandı."),
    ("ig_split_videos", "{n} Instagram post(s) have a video saved in two pieces (picture and sound). Downloading them again…", "{n} Instagram gönderisinin videosu iki parça (görüntü ve ses) olarak kalmış. Yeniden indiriliyor…"),
    ("ig_no_media_url", "{url}: the API returned no media link (can happen with reels using copyrighted music); skipped.", "{url}: API medya linki vermedi (telifli müzikli reels'te olabiliyor), atlandı."),
    ("download_failed", "Could not download {url}: {e}", "İndirilemedi {url}: {e}"),
    ("ig_api_error", "Instagram API: {e}", "Instagram API: {e}"),
    ("token_invalid", "Token is invalid or expired — renew it in Settings → Instagram. ({msg})", "Token geçersiz ya da süresi dolmuş — Ayarlar → Instagram bölümünden yenileyin. ({msg})"),
    ("connection_error", "Connection error: {e}", "Bağlantı hatası: {e}"),
    ("clipboard_busy", "Could not open the clipboard", "Pano açılamadı"),
    ("opened_by_app", "This address is opened by the app.", "Bu adresi uygulama açar."),
    ("invalid_file", "Invalid file.", "Geçersiz dosya."),
    ("not_cookies_txt", "This doesn't look like a cookies.txt (Netscape) file.", "Bu bir cookies.txt (Netscape) dosyası gibi görünmüyor."),
    ("cookie_missing", "The file has no '{name}' cookie; you may not be logged in.", "Dosyada '{name}' çerezi yok; giriş yapılmış olmayabilir."),
    ("account_not_found", "Account not found.", "Hesap bulunamadı."),
    ("post_not_found", "Post not found.", "Gönderi bulunamadı."),
    ("file_missing", "File not found on disk (it may have been deleted or moved).", "Dosya diskte bulunamadı (silinmiş/taşınmış olabilir)."),
    ("copy_failed", "Could not copy to clipboard: {e}", "Panoya kopyalanamadı: {e}"),
    ("ig_no_business", "No Facebook Page with a linked Instagram business account was found for this token.", "Bu token'a bağlı, Instagram işletme hesabı olan bir Facebook sayfası yok."),
    ("ig_no_account_in_list", "There is no Instagram account in the list.", "Hesaplar listesinde Instagram hesabı yok."),
    ("ig_test_ok", "Read {n} post(s) from @{user}.", "@{user} hesabından {n} gönderi okundu."),
    ("ui_error", "Interface error: {e}", "Arayüz hatası: {e}"),
    ("unauthorized", "unauthorized", "yetkisiz"),
    ("bad_request", "bad request", "geçersiz istek"),
    ("not_found", "not found", "bulunamadı"),
    ("bad_date", "That date wasn't understood. Use YYMMDD, e.g. 261225.", "Tarih anlaşılamadı. YYAAGG biçimini kullanın, ör. 261225."),
    ("book_locked", "accounts.xlsx is open in another program. Changes are queued and will be saved when you close it.", "accounts.xlsx başka bir programda açık. Değişiklikler bekliyor; dosya kapatılınca kaydedilecek."),
    ("book_saved", "accounts.xlsx saved.", "accounts.xlsx kaydedildi."),
    ("book_error", "accounts.xlsx could not be used and was left untouched: {e}", "accounts.xlsx kullanılamadı, dosyaya dokunulmadı: {e}"),
    ("book_invalid", "accounts.xlsx, cell {cell} is not a profile link; ignored.", "accounts.xlsx, {cell} hücresi bir profil linki değil; yok sayıldı."),
    ("book_duplicate", "accounts.xlsx, cell {cell} repeats an account; ignored.", "accounts.xlsx, {cell} hücresi bir hesabı tekrarlıyor; yok sayıldı."),
    ("tool_installing", "Downloading gallery-dl, the download tool…", "İndirme aracı gallery-dl indiriliyor…"),
    ("tool_ready", "gallery-dl {v} is ready.", "gallery-dl {v} hazır."),
    ("tool_failed", "gallery-dl could not be downloaded: {e}", "gallery-dl indirilemedi: {e}"),
    ("tool_update_failed", "Could not check for a new gallery-dl; using the current one. ({e})", "Yeni gallery-dl sürümüne bakılamadı, eldeki kullanılıyor. ({e})"),
];

pub fn tr(lang: &str, key: &str, vars: &[(&str, &str)]) -> String {
    let Some((_, en, tr)) = MESSAGES.iter().find(|(k, _, _)| *k == key) else {
        return key.to_string();
    };
    fill(if lang == "tr" { tr } else { en }, vars)
}
