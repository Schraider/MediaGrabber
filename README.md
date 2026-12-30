# Media Grabber (X / Instagram / TikTok)

Automatically downloads new photos and videos from the accounts you follow, and copies a ready-to-share text and the media file for each post with one click.
*Türkçe açıklama aşağıda.*

## Run
Double-click `MediaGrabber.exe`. Nothing has to be installed. Closing the window quits the app.

- Settings, `accounts.xlsx` and the downloads are kept in the folder of the exe. To use the app elsewhere, move the whole folder.
- On the first check the app downloads [gallery-dl](https://codeberg.org/mikf/gallery-dl) (about 22 MB), the tool that reads the sites, into `tools`. It looks for a newer version once a day, because the sites change often.

The interface is in **English** by default. Switch to Turkish with the **TR** button in the top bar or in Settings → Language.

## Use
- **Member tabs:** Sui · Haum · Jiyu · Leesol · Kya · Not defined/Group.
- **Gallery:** posts appear as cards, newest first.
  - Videos play inside the card. Posts with several photos have arrows.
  - Click a photo to view it full size.
- **Copy text:** copies the ready-to-share text (see *Copy formats*).
- **Copy photo/video:** copies the downloaded files. Paste them into Discord or a folder with Ctrl+V.
- **Filters:** account chips of the current tab (click the selected one again to show all of them), video/photo, search, and "Hide copied".
- **Event Names (E):** name the event of each date found in FanSite posts.
- **Accounts (👥):** add official and FanSite accounts per member, edit display names, and connect logins (drag in a cookies.txt file).
- **Settings (⚙):** language, text templates, time zone, check interval, download options, Instagram method, and theme.

## Official and FanSite accounts
Open **Accounts (👥)**, open a member (or **Not defined/Group**) and paste profile links, one per line.

- **Member sections (Sui, Haum, Jiyu, Leesol, Kya)** hold FanSite accounts. All their posts appear in that member's tab.
- **Not defined/Group** has two boxes: **Official accounts** and **FanSite accounts**. Each post from these goes to a member's tab when its text names exactly one member. If it names none or several, it stays in Not defined/Group.

Code names that are recognised (Latin names are not case-sensitive):

| Tab | Names |
|---|---|
| Sui | 수이, 이수빈, Sui, Lee Subin |
| Haum | 하음, 곽하음, Haum, Kwak Haum |
| Jiyu | 지유, 서지유, Jiyu, Seo Jiyu |
| Leesol | 이솔, 이수민, Leesol, Lee Sumin |
| Kya | 키야, 박지우, Kya, Park Jiwoo |

## Copy formats

| Post | Copied text |
|---|---|
| Official account | `` `{date}` [@{user} X / Instagram / Tiktok Update](<{url}>) `` |
| FanSite | `` `{date1}` **Event Name** `` and, on a second line, `<{url}>` |
| Bubble (FanSite) | `` `{date1}` **bubble** `` |

- `{date}` is the publication date. Official templates can be edited in Settings.
- `{date1}` is the **event date written in the post's text**, as `YYMMDD`.

### How `{date1}` is found
Recognised: `261225`, `20261225`, `26.12.25`, `2026-12-25`, `12/25`, `12.25`, `1225`, `Dec 25`, `25 Dec`, `12월 25일`.
- A missing year is taken from the publication date.
- With several dates, the first one that is not later than the publication is used. A complete date wins over a bare `1225`, and normal text wins over hashtags.
- With no date, the card shows `??????`. Type the date in the box under the text and press Enter.

## Event Names (E button)
1. Press **E** (left of the Accounts button). Every date found in FanSite posts is listed, newest first.
2. Click a field: suggestions taken from the texts of that date appear first, then names you used before (grey). You can also type your own.
3. Press **Enter**. The name is applied to every FanSite post of that date, in all tabs, including posts downloaded later.

- There is one name per date. For a second event on the same day, edit the text after pasting it.
- The list keeps updating while you type, without touching what you are typing.
- To change a name, edit it and press Enter. To remove it, empty the field and press Enter: suggestions come back.
- Suggestions come from simple rules (no AI), so some may be noisy.

## Bubble posts
A FanSite post whose text contains `bubble` (any capitals), `🫧` or `버블` uses the bubble format and is not listed in Event Names.
If it was detected by mistake, press **Not bubble** on the card (**It is bubble** undoes it). Official accounts are not affected.

## accounts.xlsx (the account list)
The app creates `accounts.xlsx` in its own folder the first time it starts. **This file is the list of accounts**: adding or deleting in the app changes the file, and adding or deleting links in Excel (then saving) changes the app.

| Sui | Haum | Jiyu | Leesol | Kya | Group: official | Group: FanSites |
|---|---|---|---|---|---|---|
| C | E | G | I | K | M | O |

- Links start on **row 7**. Type full profile links, e.g. `https://x.com/name`, `https://www.instagram.com/name/`, `https://www.tiktok.com/@name`.
- The narrow column to the left of each link column is managed by the app:
  - **b**: the FanSite has posted at least one bubble post. It stays, unless all of them are marked "Not bubble".
  - **Pale red (#FFA8A8)**: no new photo or video post for 15 days or more. A failed check (for example expired cookies) never adds it.
- Keep the headers on rows 5 and 6 where they are (don't insert rows or columns above or between the lists).
- While the file is open in Excel the app can't write to it. Changes wait and are saved after you close it.
- Use the file only for accounts: charts, images or shapes added to it may be lost when the app saves.
- Display names and the on/off switches are set in the app, not in the file.

## Moving from the Python version
1. Close the old app and make a copy of its folder as a backup.
2. Put `MediaGrabber.exe` into that folder and start it. It reads the same `config.json`, `durum.json`, `accounts.xlsx`, cookies files and downloads, and downloads nothing twice.
3. The `.py` files, `baslat.bat`, `requirements.txt` and `web` are no longer needed.

## Login
- **TikTok:** works without logging in.
- **Instagram FanSites** are usually personal accounts: use the *With cookies* method (the official API only reads Business/Creator accounts).
- **Instagram video quality:** with cookies, videos are downloaded as ready-made files with sound. If `ffmpeg.exe` is in the `tools` folder (or on the PATH), the app takes Instagram's separate picture and sound streams instead and joins them; these can have a higher resolution.
- **X and Instagram:**
  1. Install the "Get cookies.txt LOCALLY" extension in Chrome.
  2. Log in on the site and press Export.
  3. Drop the downloaded file into Accounts → Login status.
- **Never share your cookies.txt files.** They are the keys to your accounts.

## Build from source
Written in Rust. The interface in `web` is built into the exe.

```
cargo build --release          # target\release\MediaGrabber.exe
cargo test                     # also compares the text rules with answers of the Python version
cargo run -- --data C:\some\folder
```

| File | What it does |
|---|---|
| `src/main.rs` | window, start and exit |
| `src/server.rs` | local web server behind the window |
| `src/engine.rs` | checks, downloads, repeat timer, marks |
| `src/fansite.rs` | member, date, bubble and Event Name rules |
| `src/accounts_book.rs` | `accounts.xlsx` |
| `src/posts.rs` | list of downloaded posts |
| `src/net.rs` | gallery-dl updates, Instagram API |
| `src/win.rs` | clipboard and other Windows calls |

---

## Türkçe

Takip edilen hesaplardaki yeni fotoğraf ve videoları otomatik indirir. Her gönderi için hazır paylaşım metnini ve medya dosyasını tek tıkla kopyalar.

- **Çalıştırma:** `MediaGrabber.exe` dosyasına çift tıkla. Kurulum gerekmez. İlk kontrolde indirme aracını (gallery-dl, yaklaşık 22 MB) kendisi indirir.
- **Python sürümünden geçiş:** `MediaGrabber.exe` dosyasını eski klasörün içine koyup aç. Ayarların, hesapların ve indirdiklerin aynen kalır.
- **Dil:** Arayüz varsayılan olarak İngilizcedir. Üst çubuktaki **TR** butonu ya da Ayarlar → Dil ile Türkçeye geçebilirsin.
- **Metni kopyala / Fotoğrafı-Videoyu kopyala:** Metni ya da dosyanın kendisini kopyalar. Discord'a Ctrl+V ile yapıştırabilirsin.
- **Giriş:**
  - TikTok girişsiz çalışır.
  - X ve Instagram için Chrome'daki "Get cookies.txt LOCALLY" eklentisiyle Export yap. İnen dosyayı Hesaplar → Giriş durumu bölümüne sürükle.
- **Instagram video kalitesi:** Çerezle girişte videolar sesli, hazır dosya olarak iner. `tools` klasöründe (ya da PATH'te) `ffmpeg.exe` varsa uygulama ayrı görüntü ve ses akışlarını indirip birleştirir; bunların çözünürlüğü daha yüksek olabilir.
- **cookies.txt dosyalarını kimseyle paylaşma.**