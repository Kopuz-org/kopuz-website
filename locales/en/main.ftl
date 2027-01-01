## Nav
nav-features = Features
nav-download = Download
nav-lang-label = Language

## Hero
hero-title-1 = One player for
hero-title-2 = all your music.
hero-desc = Kopuz puts your local files, your NAS, your own server, and your streaming accounts in one library. It’s free and open source.
hero-cta-download = Download
hero-screenshot-alt = Kopuz home screen

## Features
features-title = Features
features-source-local = Local files
features-source-jellyfin = Jellyfin
features-source-navidrome = Navidrome
features-source-subsonic = Subsonic API
features-source-nextcloud = Nextcloud
features-source-ytmusic = YouTube Music
features-source-applemusic = Apple Music
features-source-soundcloud = SoundCloud
features-source-spotify = Spotify

feat-local-title = Folders and servers
feat-local-desc = Add local folders or connect a Jellyfin or Subsonic-compatible server, such as Navidrome or Bandcamp’s Subsonic beta. Tracks from every source you add show up in one library, and Subsonic keeps your queue in sync across clients.
feat-theming-title = Themes
feat-theming-desc = Pick one of 27 built-in light and dark themes, import community themes from the Marketplace, match your desktop wallpaper with Matugen or pywal, or build your own theme from scratch.
feat-native-title = System media controls
feat-native-desc = Control playback from your system’s media keys and controls: MPRIS on Linux, Now Playing on macOS, and the media overlay on Windows.
feat-android-title = Android and Android Auto
feat-android-desc = Native Jetpack Compose app with Material 3 Expressive for 64-bit ARM phones on Android 12 (API 31) or later. Browse your library and ask for music by voice on Android Auto, swipe between tracks, and switch to AMOLED black.
feat-lyrics-title = Synced lyrics and romanization
feat-lyrics-desc = Read synced, word-timed, or plain lyrics with automatic romanization for Japanese, Chinese, Korean, and other scripts. The current line stays centered while the rest blur, instrumental breaks show as gaps, and you can shift the timing by hand or let Kopuz measure output latency.
feat-eq-title = Equalizer
feat-eq-desc = Use a 10-band equalizer with built-in presets or your own settings.
feat-fav-title = Favorites and playlists
feat-fav-desc = Keep favorites on your device or sync them with your server. Create playlists, organize them into folders, add whole albums at once, import or export M3U files, and sync playlists to your server.
feat-scrobble-title = Scrobbling
feat-scrobble-desc = Send what you play to Last.fm, Libre.fm, or ListenBrainz. On Jellyfin, you can also use the ListenBrainz plugin.
feat-radio-title = Internet radio
feat-radio-desc = Play internet radio stations and see what’s playing on each stream.
feat-offline-title = Offline downloads
feat-offline-desc = Download tracks from sources that allow it and play them without a connection.
feat-fonts-title = Custom font
feat-fonts-desc = Choose the font the interface uses.
feat-discord-title = Discord status
feat-discord-desc = Show the track you’re playing on your Discord profile.
feat-search-title = Search
feat-search-desc = Find artists, albums, and tracks from the main view or the quick search overlay.
feat-genre-title = Genres
feat-genre-desc = Browse tracks from your folders and servers by genre.
feat-logs-title = Play counts
feat-logs-desc = Kopuz counts your plays on your device, so you can see how often you’ve played each track.
feat-i18n-title = Languages
feat-i18n-desc = Use Kopuz in any of 28 languages.
feat-ytdlp-title = YouTube downloader
feat-ytdlp-desc = Paste a YouTube or YouTube Music link to a song, album, or playlist. Kopuz downloads it with its own YouTube client, tags it with title, artist, album, and cover art, and files it by album. Best audio keeps the original stream and needs nothing installed. To convert to MP3, FLAC, or WAV, install ffmpeg.
feat-crossfade-title = Smart crossfade, gapless, and ReplayGain
feat-crossfade-desc = Blend transitions between tracks with smart crossfade (which keeps album tracks gapless and trims trailing silence), turn crossfade off for pure gapless playback, and normalize loudness with ReplayGain.
feat-channels-title = Channel modes
feat-channels-desc = Play in stereo or mono, use only the left or right channel, or swap them.
feat-youtube-title = YouTube Music
feat-youtube-desc = Browse, search, and start mix radio from any track. Discover suggests songs, albums, artists, and moods, and artist pages show top songs, releases, and related artists. Sign in for your library, Liked Music, and playlists, or browse without an account.
feat-applemusic-title = Apple Music
feat-applemusic-desc = Browse the catalog and your library, sync favorites, edit playlists, start radio, download tracks on desktop, and read word-timed lyrics. Uses Widevine on desktop and built-in MediaDrm on Android.
feat-nextcloud-title = Nextcloud
feat-nextcloud-desc = Connect over WebDAV, choose library folders for each server, and stream or download tracks. Kopuz caches cover art and reads track lengths from file headers.
feat-metadata-title = Artist images
feat-metadata-desc = Show an album cover or an artist photo from Jellyfin or Subsonic. When there’s no photo, Kopuz uses album art.
feat-debug-title = Logs and crash reports
feat-debug-desc = Find your logs and crash reports, and share them when you report a bug.
feat-cleanup-title = Library cleanup
feat-cleanup-desc = When you rescan, Kopuz removes tracks whose files are gone.
feat-soundcloud-title = SoundCloud
feat-soundcloud-desc = Sign in once in your browser. Then search SoundCloud, play MP3 and Go+ AAC/HLS streams, like tracks, use your liked tracks as favorites, and open your playlists (read-only).
feat-spotify-title = Spotify
feat-spotify-desc = Browse your saved tracks, albums, playlists, and Discover, search, and scrobble. Play on desktop with Spotify Soloist (no browser tab needed), through Spotify’s Web Playback SDK, or on any Spotify Connect device. You need Spotify Premium to play music.
feat-miniplayer-title = Mini player
feat-miniplayer-desc = Open a small now-playing window from the bottom bar.
feat-tray-title = Minimize to tray
feat-tray-desc = Keep Kopuz playing in the system tray after you close the window. On Linux, you need an appindicator library.
feat-badges-title = File type badges
feat-badges-desc = Local tracks show their file format, like MP3, FLAC, or WAV.

## What's new
new-title = What’s new in Kopuz

## Performance
perf-skip-label = Incremental scans
perf-skip-desc = Rescans only index new and changed files instead of rebuilding your library.
perf-parallel-label = Parallel startup
perf-parallel-desc = Kopuz loads your library, playlists, and settings at the same time when it starts.
perf-art-label = Album art cache
perf-art-desc = Kopuz caches album covers so it loads each one once.
perf-lazy-label = Lazy images
perf-lazy-desc = Images load only when they scroll into view.
perf-io-label = Background scans
perf-io-desc = Library scans run in the background while you keep listening.
perf-http-label = Artwork downloads
perf-http-desc = Kopuz downloads artwork from your servers once and reuses it.
perf-sort-label = Fast sorting
perf-sort-desc = Sorting stays fast on lists with thousands of tracks.

## Install
install-cargo-title = Cargo (crates.io)
install-cargo-desc = Install the latest version with Cargo:
install-nix-title = Nix / NixOS
install-nix-run = Run it without installing:
install-nix-profile = Or add it to your profile:
install-nix-note = The NixOS flake uses a Cachix binary cache, so you don’t build Kopuz yourself.
install-aur-title = AUR (Arch Linux)
install-aur-desc = Install it with your AUR helper:
install-flatpak-title = Flatpak
install-flatpak-desc = Install Kopuz from Flathub:
install-flatpak-note = Flatpak updates Kopuz along with your other apps.
install-appimage-title = AppImage
install-appimage-desc-1 = Download it from GitHub Releases and run it. On Linux, make sure
install-appimage-desc-2 = { " " }and
install-appimage-desc-3 = { " " }are installed.
install-appimage-note-1 = On Arch, if it crashes with a WebKitNetworkProcess error, start it with
install-appimage-note-2 = .
install-macos-title = macOS
install-macos-desc-1 = Download the
install-macos-desc-2 = { " " }from GitHub Releases. If macOS blocks it, remove the quarantine flag:
install-macos-homebrew = Install the Apple silicon build from the Homebrew tap:
install-android-title = Android
install-android-desc = Get Kopuz from Google Play, or download the signed arm64-v8a APK from GitHub Releases. You need Android 12 (API 31) or later.
install-android-note = If your installed APK came from another source, uninstall it before you install this one.

## Nextcloud
nextcloud-subtitle = Add it in Settings → Library → Add → Nextcloud.
nextcloud-connect-title = Use an app password
nextcloud-connect-desc = Enter your Nextcloud URL, your username, and an app password. Create the app password in Nextcloud under Settings → Security; you can revoke it at any time.
nextcloud-folders-title = Choose library folders
nextcloud-folders-desc = Pick one or more library folders for each server. Kopuz reads the WebDAV folder tree, caches cover art, and reads track lengths from file headers.
nextcloud-webdav-title = Plain WebDAV
nextcloud-webdav-desc = Your library follows your folder layout, without playlists or radio. If Nextcloud Music offers a Subsonic endpoint, connect that instead for better metadata and playlists.
nextcloud-playback-title = Stream or download
nextcloud-playback-desc = Play files straight from your server or download them to listen offline. Your audio never passes through Kopuz servers.

## YouTube Music
ytmusic-subtitle = Add it in Settings → Library → Add → YouTube Music.
ytmusic-token-title = No helper needed
ytmusic-token-desc = You can play without signing in, and you don’t need to install a helper.
ytmusic-signin-title = Sign in with a browser
ytmusic-signin-desc = Kopuz opens Google sign-in in a separate browser profile and reads the session cookies from it. Once you sign in, you get your library, Liked Music, playlists, and followed artists.
ytmusic-signin-note = Kopuz uses your default browser. You can pick Firefox, Chrome, Chromium, Brave, Edge, Vivaldi, Helium, LibreWolf, Zen, or Floorp instead.
ytmusic-anon-title = Anonymous mode
ytmusic-anon-desc = Browse and search without signing in or storing cookies. You can open artist, album, and playlist pages, start mix radio, and play public tracks, but you can’t like tracks or see a library.
ytmusic-premium-title = Premium quality
ytmusic-premium-desc = With a Music Premium account, Kopuz plays and downloads the higher-quality streams through its own YouTube client. Anonymous mode can’t play Premium-only tracks.

## Apple Music
applemusic-subtitle = Add it in Settings → Library → Add → Apple Music.
applemusic-signin-title = Sign in or paste a token
applemusic-signin-desc = On desktop, Kopuz opens Apple Music in a separate Chromium-based browser profile. You can also paste a media-user-token yourself.
applemusic-playback-title = Widevine on desktop
applemusic-playback-desc = Apple Music playback needs a Widevine CDM, either from a browser you’ve installed or from Mozilla’s plugin service. Kopuz doesn’t include one.
applemusic-features-title = Supported features
applemusic-features-desc = Browse the catalog and your library, sync favorites, add and remove playlist tracks, start track and playlist radio, download on desktop, and read word-timed lyrics.
applemusic-android-title = Android playback
applemusic-android-desc = Sign in through an in-app web view and stream directly using Android’s built-in Widevine MediaDrm. Offline downloads of DRM-encrypted tracks aren’t supported on Android because hardware DRM decrypts only during playback.

## SoundCloud
soundcloud-subtitle = Add it in Settings → Library → Add → SoundCloud.
soundcloud-signin-title = One-time browser sign-in
soundcloud-signin-desc = You don’t need a URL, password, or token. Kopuz opens SoundCloud sign-in in a separate browser profile, and deletes that profile when you remove the source.
soundcloud-features-title = Supported features
soundcloud-features-desc = Search, play MP3 and Go+ AAC/HLS streams, use liked tracks as favorites, like and unlike tracks, and open playlists (read-only).

## Spotify setup
spotify-guide-subtitle = Kopuz uses Spotify’s official Web API and browser playback. It never sees your password or relays the audio.

## Feature guides
guides-title = Guides

## Privacy and storage
privacy-local-title = One local database
privacy-local-desc = Kopuz keeps your library, playlists, favorites, play counts, and source data in kopuz.db, and your preferences next to it in settings.toml.
privacy-accounts-title = Separate sign-ins
privacy-accounts-desc = Each source keeps its own sign-in and favorites. Browser sign-ins use separate profiles, not your everyday browser session.
privacy-files-title = Cache and logs
privacy-files-desc = Album art and offline tracks go in your system cache folder. You can open or export logs from Settings.

## Requirements
requirements-title = Requirements and limitations

## About the name
about-title = What is a kopuz?
about-desc-1 = The kopuz is an old Turkic string instrument that bards and shamans played. It’s thought to be an ancestor of several Central Asian lutes.
about-desc-2 = In Turkic legend, it belongs to Dede Korkut, a bard. The Kyrgyz komuz and the Kazakh kobyz are related instruments. The xomus, despite the similar name, isn’t.

## Community
community-title = Contribute to Kopuz
community-issues-title = Issues
community-issues-desc = Report a bug or pick up an open task.
community-discussions-title = Discussions
community-discussions-desc = Ask questions and suggest changes.
community-discord-desc = Chat with users and contributors.
community-contribute-title = Contribute
community-contribute-desc = Get the source code, set up a dev environment, or help translate.

## Platforms
platforms-title = Download Kopuz
platforms-windows = Windows
platforms-macos = macOS
platforms-macos-note = Apple silicon only
platforms-linux = Linux
platforms-android = Android
platforms-android-note = ARM64 · Android 12+ · API 31+

## Support
support-title = Support Kopuz
support-subtitle = Kopuz is free and open source. Your donations pay for its development.
support-gh = GitHub Sponsors
support-bmc = Buy Me a Coffee
support-usdt-note = (Solana chain)

## Sponsors
sponsors-cta = Become a Sponsor

## Footer
footer-license = EUPL v1.2 | Free and Open Source
footer-github = GitHub
footer-releases = Releases
footer-issues = Issues
footer-discord = Discord

## Page meta
home-title = Kopuz: free open-source music player

home-meta-desc = Kopuz is a free music player for desktop and Android. Play local files, SMB shares, Jellyfin, Subsonic, YouTube Music, Spotify, and more in one library.
home-meta-keywords = Kopuz, music player, Jellyfin, Navidrome, Subsonic, SMB, NAS, Clippsly, Nextcloud, YouTube Music, Apple Music, SoundCloud, Spotify, open source, Android, Linux, macOS, Windows, lyrics, equalizer
og-title = Kopuz: free open-source music player
og-desc = A free music player for local files, servers, and streaming services on desktop and Android, with synced lyrics, themes, and a 10-band equalizer.
og-image-alt = Kopuz music player
twitter-title = Kopuz: free open-source music player
twitter-desc = Play local files, SMB shares, Jellyfin, Subsonic, YouTube Music, SoundCloud, Spotify, and more in one library.

## Deep link (/j)
join-title = Opening Kopuz…
join-opening = Opening Kopuz…
join-fallback = Kopuz didn’t open. Don’t have it yet?
join-no-payload = This link doesn’t include a queue.
join-download = Download Kopuz

## Privacy policy
footer-privacy = Privacy
privacy-english-note = This policy is written in English. Translations of the site don’t change it.
privacy-back = Go to the home page

## Home page (2026 redesign)
nav-home = Home
footer-license-line = EUPL 1.2, free and open source
hero-release = Latest release
hero-cta-download-for = Download for
home-sources-title = Play music from
source-local = Local folders
source-navidrome = Navidrome and Subsonic
source-radio = Internet radio
home-see-all-features = See all features
home-get-title = Get Kopuz
home-also-on = You can also install Kopuz with Nix, the AUR, Flatpak, or Homebrew, or build it from source.
home-sponsors-title = Sponsors
home-sponsor-cta = Sponsor on GitHub

## Shared controls
copy = Copy
copied = Copied
copy-address = Copy { $coin } address

## Chrome
nav-primary-aria = Primary navigation
nav-menu-open = Open menu
nav-menu-close = Close menu
footer-nav-aria = Footer
theme-use-light = Use light theme
theme-use-dark = Use dark theme
theme-leave-moe = Leave moe mode
mode-simple = Simple site
mode-full = Full site

## Page titles
features-page-title = Kopuz features: sources, lyrics, themes, and playback
download-page-title = Download Kopuz for Windows, macOS, Linux, and Android
guides-page-title = Kopuz setup guides for servers and streaming services
support-page-title = Support Kopuz: sponsors, donations, and community
notfound-page-title = Page not found | Kopuz
guide-title-suffix = setup guide | Kopuz

## Not found
notfound-title = Page not found.
notfound-desc = Nothing’s playing at this address.
notfound-home = Go to the home page

## Features page
features-group-sources = Sources
features-group-playback = Playback
features-group-library = Library
features-group-desktop = Desktop
features-group-android = Android
features-group-integrations = Integrations
features-group-performance = Performance
features-group-privacy = Privacy
features-jump-aria = Feature groups
features-privacy-link = Read the privacy policy

## Download page
install-other-title = Other ways to install
req-spotify = Needs Premium, your own Client ID, and Spotify Soloist or a supported browser (see the Spotify guide).
req-applemusic = Uses Widevine CDM on desktop and built-in MediaDrm on Android (DRM offline downloads are desktop-only).
req-nextcloud = Plain WebDAV has no playlists or radio; connect a Subsonic endpoint if your server provides one.
req-android = Requires ARM64 and Android 12 (API 31) or later. Android Auto is included.
req-appimage = GPUI needs a Vulkan GPU on Wayland or X11. System tray icons need libayatana-appindicator.
req-ytmusic = Anonymous mode can’t play Premium-only tracks. Sign in with a Music Premium account to play them.
req-crossfade = Crossfade, smart crossfade, and gapless playback work across desktop and Android through Kopuz’s audio engine, but not when Spotify plays inside an external browser tab or Connect device.
req-spotify-limits-label = Spotify limits
req-spotify-limits = In Development Mode, an app allows up to five listeners, search returns up to ten results per type, playlists are read-only, and downloads, radio, tag editing, the equalizer, and crossfade are off.

## Support page
support-note = I’m Temidaradev, and I build Kopuz. I’m a student without a steady income, so sponsors are what let me keep working on Kopuz while I study.
support-goal-label = GitHub Sponsors goal
support-goal-amount = ${ $current } of ${ $goal } per month
support-goal-aria = GitHub Sponsors goal progress
support-crypto-summary = Crypto addresses
sponsors-tier-special = Special
sponsors-tier-monthly = Monthly
sponsors-tier-past-monthly = Past monthly
sponsors-tier-one-time = One-time


## Added in the 2026 copy pass
features-source-smb = SMB and NAS
features-source-clippsly = Clippsly
feat-smb-title = SMB and NAS
feat-smb-desc = Add an SMB 2 or 3 share, or a folder inside one, as a library. Kopuz reads embedded tags and cover art and plays straight from the share with seeking, so you don’t have to mount it.
feat-clippsly-title = Clippsly
feat-clippsly-desc = Sign in with your Clippsly username and an app password from clippsly.app. Stream and download from your locker, manage Clippsly playlists, upload audio files, and check your storage use.
feat-updates-title = Automatic updates
feat-updates-desc = On desktop, a banner tells you when a new version is out, and Kopuz downloads and installs it for you.
feat-cli-title = Daemon, CLI, and deep links
feat-cli-desc = The player runs as a daemon, kopuzd, that every frontend connects to. Use kopuzctl to control playback, configure sources, and run library jobs from a terminal or script, open pages or tracks via kopuz:// links, or speak gRPC directly.
install-android-play = Get it on Google Play
footer-made-with = Website made with
footer-love = love
footer-made-by = by
source-smb = SMB and NAS
source-clippsly = Clippsly
dl-file-exe = Setup (.exe)
dl-file-msi = Installer (.msi)
dl-file-dmg = Disk image (.dmg)
dl-file-appimage = AppImage
dl-file-deb = Debian and Ubuntu (.deb)
dl-file-rpm = Fedora and RHEL (.rpm)
dl-file-apk = APK
dl-release-page = Release page
dl-dialog-ready = Latest release: { $version }. Choose the installer for your device.
dl-dialog-close = Close
dl-dialog-release = See the release on GitHub
guide-nextcloud-summary = Connect over WebDAV with an app password, then pick your library folders.
guide-ytmusic-summary = Sign in through your browser, or listen without an account.
guide-applemusic-summary = Sign in, stream via Widevine on desktop or MediaDrm on Android, and see what’s supported.
guide-soundcloud-summary = Sign in once in your browser and see what the source supports.
guide-spotify-summary = Create a developer app, add its Client ID, and pick where to play.

## Player bar section names
chapter-home = Home
chapter-sources = Sources
chapter-download = Download
chapter-sponsors = Sponsors
chapter-whats-new = What’s new
chapter-name = The name
chapter-not-found = Not found
chapter-privacy = Privacy
chapter-install = Install
chapter-requirements = Requirements
chapter-support = Support
chapter-community = Community
chapter-features = Features
chapter-guides = Guides

## SMB and NAS guide
guide-smb-summary = Point Kopuz at a share on your NAS and sign in with your NAS account.
smb-subtitle = Choose SMB / NAS in the source selector. You don’t need to mount the share first.
smb-share-title = Point it at a share
smb-share-desc = Enter the URL of a share, or of a folder inside one, for example:
smb-share-port = If your NAS uses a port other than the default, add it to the URL:
smb-signin-title = Sign in with your NAS account
smb-signin-desc = Use your NAS username and password. For a domain account, enter DOMAIN\username. Kopuz needs SMB 2 or 3 and an account: it doesn’t search the network for shares or sign in as a guest.
smb-library-title = How the library works
smb-library-desc = Kopuz scans the share and its subfolders for audio files and reads their embedded tags and cover art. It plays straight from the share, with seeking, on Android too. Your favorites are kept in Kopuz.
smb-limits-title = The share stays read-only
smb-limits-desc = Kopuz doesn’t change anything on the share, so you can’t edit tags there, keep playlists on it, or download its tracks for offline listening.

## Clippsly guide
guide-clippsly-summary = Sign in with an app password, stream your locker, and upload music.
clippsly-subtitle = Add Clippsly from the source settings.
clippsly-signin-title = Sign in with an app password
clippsly-signin-desc = Create an app password at clippsly.app. Then sign in to Kopuz with your Clippsly username and that app password.
clippsly-locker-title = Your locker
clippsly-locker-desc = Browse and stream the music in your Clippsly locker, and download tracks to play offline.
clippsly-upload-title = Upload music
clippsly-upload-desc = Upload audio files from the source’s settings card. Kopuz refreshes your library when the whole batch finishes. The card also shows how much storage you’re using; Clippsly sets your quota.
clippsly-bonus = Link Kopuz to your Clippsly account and Clippsly adds 3 GB of storage for free.
clippsly-limits-title = Playlists
clippsly-limits-desc = Browse, create, and edit your Clippsly playlists directly from Kopuz.
clippsly-site = Go to clippsly.app
home-sources-local = On your computer
home-sources-server = Your own server
home-sources-streaming = Streaming
home-sources-plugin-note = Every source is an official plugin that ships with Kopuz.

## Page descriptions
features-meta-desc = See what Kopuz does: local files, audio CDs, SMB, Jellyfin, Subsonic, and streaming sources, AirPlay and Cast, synced lyrics with romanization, 27 themes, WASM plugins, and a 10-band equalizer.
download-meta-desc = Download Kopuz for Windows, macOS, Linux, and Android. Pick GPUI, WinUI 3, or experimental SwiftUI and Qt editions, or install with Flatpak, the AUR, Nix, Homebrew, or Google Play.
guides-meta-desc = Kopuz guides: get started, change themes, install plugins, use the command line, and set up Nextcloud, SMB, YouTube Music, Apple Music, SoundCloud, Spotify, Clippsly, and audio CDs.
support-meta-desc = Kopuz is free and run by volunteers. Sponsor the project on GitHub or donate in crypto, see who supports it, and join the community on Discord.
guide-nextcloud-meta-desc = Connect Kopuz to your Nextcloud server over WebDAV. Create an app password, pick the folders that hold your music, and stream your library on any device.
guide-smb-meta-desc = Play music straight from an SMB share on your NAS in Kopuz. Enter the share URL, sign in with your NAS account, and see what works on a read-only share.
guide-ytmusic-meta-desc = Set up YouTube Music in Kopuz. Sign in through your browser or listen without an account, and see which tracks need Premium and how playback works.
guide-applemusic-meta-desc = Set up Apple Music in Kopuz. Sign in or paste a media-user-token, play via Widevine on desktop or MediaDrm on Android, and see supported features.
guide-soundcloud-meta-desc = Set up SoundCloud in Kopuz with a one-time sign-in through your browser. Then see what the source supports: likes, playlists, search, and streaming.
guide-spotify-meta-desc = Set up Spotify in Kopuz. Create a Spotify developer app, add its Client ID and redirect URL, and choose which Spotify Connect device plays your music.
guide-clippsly-meta-desc = Connect Clippsly to Kopuz with an app password. Stream and download the music in your Clippsly locker, and upload new tracks right from Kopuz.

## Spotify guide
spotify-ways-title = Two ways to use Spotify
spotify-ways-builtin-lead = The built-in source
spotify-ways-builtin = Brings in your saved tracks, albums and playlists, plus a Discover page and search. Play through Spotify Soloist (no browser tab needed), a browser tab, or any Spotify Connect device. You need a Spotify developer app of your own for this one, and the rest of this page walks you through it.
spotify-ways-plugin-lead = The Spotify Premium plugin
spotify-ways-plugin = Skips the developer app. Install it from Settings → Marketplace and sign in on Spotify’s own page in your browser. Your library, liked songs and playlists then play through Kopuz’s own audio engine. Both options need Premium.
spotify-plugin-link = See the Spotify Premium plugin on GitHub
spotify-before-title = Before you start
spotify-before-premium-lead = Spotify Premium
spotify-before-premium = The Web Playback SDK won’t stream on a free account. You can still browse your library, you just can’t play it.
spotify-before-client-lead = Your own Client ID
spotify-before-client = Kopuz doesn’t ship one. Making your own takes about two minutes.
spotify-before-browser-lead = A supported browser
spotify-before-browser = Chrome, Edge, Brave, Chromium, Vivaldi, Helium, or Safari on macOS. Firefox is out: a long-standing bug in the SDK kills playback a few seconds in, so Kopuz won’t pick it.
spotify-helium-note = On Helium, put the Widevine files where the browser expects them first, or playback won’t start. The Helium issue tracker has the details, and on NixOS you can link them in with hjem.
spotify-app-title = Create your Spotify app
spotify-app-1-title = Open the developer dashboard
spotify-app-1-desc = Log in with the account you want to listen with.
spotify-app-2-title = Click Create app
spotify-app-2-desc = The name and description can be anything. Only you will see them.
spotify-app-3-title = Add the redirect URI
spotify-app-3-desc = Paste this under Redirect URIs exactly as it is, with no slash at the end. Spotify compares it letter by letter, and a typo here is the most common reason sign-in fails.
spotify-app-3-note = Use 127.0.0.1, not localhost. Since 27 November 2025 Spotify only accepts HTTPS addresses or a loopback IP, so an app set up with localhost won’t sign in.
spotify-app-4-title = Pick the APIs
spotify-app-4-desc = Under “Which API/SDKs are you planning to use?”, tick both Web API and Web Playback SDK.
spotify-app-5-title = Copy the Client ID
spotify-app-5-desc = Save, open the app’s settings and copy the Client ID. You won’t need the Client Secret, because Kopuz signs in with PKCE.
spotify-app-6-title = Add everyone who’ll listen
spotify-app-6-desc = Under User Management, add the name and email of every Spotify account that will sign in, yours included.
spotify-devmode-note = New apps start in Development Mode. That means five listed users at most, the owner needs Premium, and some parts of the API are cut down. That’s Spotify’s rule, not something Kopuz can change.
spotify-add-title = Add the source in Kopuz
spotify-add-desc = Go to Settings → Library → Add → Spotify, paste your Client ID and save. Kopuz opens Spotify’s consent page in your browser. Once you approve, Spotify sends you back to a tiny listener Kopuz runs on 127.0.0.1:8898 for those few seconds, so make sure nothing else is using that port. After that Kopuz keeps you signed in by itself.
spotify-play-title = Playing music
spotify-play-tab = Add a personal Spotify Soloist API key in the Spotify source settings to play natively on desktop without keeping a browser tab open. Otherwise, the first time you press play Kopuz opens a small player tab in a supported browser. Leave it in the background and control everything from Kopuz: play and pause, seeking, volume, your queue and your media keys. The tab closes when you quit.
spotify-play-click = Browsers keep a page silent until you’ve clicked on it. If the very first track just sits there, click once anywhere in that tab and it’ll start.
spotify-play-connect = You can also send the music to a Spotify Connect device, like your phone, the Spotify desktop app, a speaker or a TV. Pick one from the device button in the bottom bar and no browser tab is involved at all. Progress and the current track stay in sync, and so does your system’s media widget. Choose “kopuz (this app)” to come back.
spotify-settings-title = Two settings worth knowing
spotify-settings-browser-lead = Spotify playback browser
spotify-settings-browser = Which browser opens the player tab. Automatic uses the first supported one it finds.
spotify-settings-device-lead = Spotify playback device
spotify-settings-device = What Kopuz does if Spotify is already playing somewhere when it starts. Other device, the default, joins that session and follows along instead of pulling the music away. This app always plays locally. Both settings are on the Spotify row under Settings → Library.
spotify-get-title = What you get
spotify-get-desc = Saved tracks become your favorites, saved albums become your library, and your playlists are there to browse and play. There’s a Discover page with On repeat, Jump back in and All-time favorites, search across tracks, albums and artists, liking and unliking, and scrobbling to Libre.fm and ListenBrainz like any other source.
spotify-limits-title = What Spotify limits
spotify-limits-intro = Most of the rough edges come from Spotify’s Development Mode, not from Kopuz:
spotify-limit-search = Search returns ten results per type at most.
spotify-limit-playlists = Playlists are read-only. You can play them, but you can’t create or edit them.
spotify-limit-followed = Playlists you only follow may look empty. Spotify only shares the tracks of playlists you own or collaborate on, and editorial ones like Discover Weekly and Release Radar are closed to outside apps.
spotify-limit-downloads = No downloads, tag editing or radio for Spotify tracks.
spotify-limit-audio = No equalizer, crossfade or gapless playback. The browser owns that audio, so Kopuz’s own audio features can’t reach it.
spotify-trouble-title = If something goes wrong
spotify-trouble-browser-lead = “Spotify playback needs Chrome, Edge, Brave…”
spotify-trouble-browser = Kopuz couldn’t find a supported browser. Install one, then pick it under Settings → Library.
spotify-trouble-signin-lead = Sign-in never finishes
spotify-trouble-signin = Check the redirect URI on your Spotify app letter by letter, make sure it says 127.0.0.1 and not localhost, and check that nothing else is using port 8898.
spotify-trouble-friend-lead = A friend can’t sign in
spotify-trouble-friend = Add them under User Management in your Spotify app first. Development Mode allows five users in total.
spotify-trouble-auth-lead = Auth errors after Kopuz was closed for a while
spotify-trouble-auth = Kopuz refreshes the token when it starts, so give it a moment. If it keeps happening, remove the Spotify source and add it again.
spotify-trouble-discover-lead = The Discover page is empty
spotify-trouble-discover = If you signed in before updating Kopuz, your sign-in may be missing permissions Discover needs. Sign out and back in.
spotify-trouble-tab-lead = The tab plays but Kopuz looks stuck, or the other way round
spotify-trouble-tab = Closing the player tab yourself disconnects it. Press play in Kopuz and it opens a fresh one.

## Audio CD guide
guide-audiocd-summary = Play CDs from your drive, rip them to FLAC, and get track names from MusicBrainz.
guide-audiocd-meta-desc = Play audio CDs in Kopuz on Windows, macOS, and Linux and rip them to tagged FLAC. Install the CD libraries, insert a disc, and get names and cover art from MusicBrainz.
audiocd-subtitle = Desktop Kopuz plays audio CDs and rips them to lossless FLAC. The drive has to be in the computer running the player daemon, even when you control Kopuz from somewhere else.
audiocd-setup-title = Install the CD libraries
audiocd-setup-desc = Kopuz reads discs through libcdio and libcdio-paranoia, and uses ffmpeg to write FLAC. They’re optional, so you only need them if you want CDs. The Nix package and dev shell already include them.
audiocd-setup-macos = Install both from Homebrew with the command below.
audiocd-setup-windows = Install libcdio-paranoia from MSYS2 UCRT64 and add its bin folder to PATH, or copy the DLLs and their dependencies next to Kopuz.
audiocd-setup-linux = Install your distro’s libcdio and libcdio-paranoia packages, and make sure your user is allowed to read the drive.
audiocd-play-title = Play a disc
audiocd-play-desc = Put a CD in and Kopuz asks whether you want to switch to it. Pick Not now to keep listening to whatever’s on; the disc waits in the source switcher until you take it out.
audiocd-play-eject = A CD is never saved as a source. When you eject the one you’re playing, Kopuz goes back to your previous source with playback stopped. There’s nothing to mount and nothing to sync.
audiocd-rip-title = Rip to FLAC
audiocd-rip-1 = Open the disc’s album and choose Rip to FLAC.
audiocd-rip-2 = Enter a full folder path on the computer running the daemon. Playback stops while Kopuz rips.
audiocd-rip-3 = Add that folder to a local library if you want the tracks there. Each file is named after the disc and carries its tags.
audiocd-rip-note = Files that already exist are skipped. If you cancel, the finished tracks stay and the half-written one is removed.
audiocd-meta-title = Track names and cover art
audiocd-meta-desc = In the background, Kopuz looks the disc up on MusicBrainz. When it finds a match you get the album, artist and track names, and the front cover from the Cover Art Archive if there is one. Rips get the same tags, the MusicBrainz IDs and the embedded cover. Offline, or with a disc nobody has added yet, the tracks just keep their numbers and everything else still works.
audiocd-smooth-title = Why playback stays smooth
audiocd-smooth-desc = A separate worker reads ahead and keeps up to 30 seconds of audio in memory, so a drive that stalls for a moment won’t cut the music. If that buffer ever runs dry, Kopuz refills five seconds before it carries on. Skipping between tracks reuses the open drive after checking it’s still the same disc. A long stall or a badly scratched disc can still stop playback, and CD tracks don’t crossfade, so two readers never fight over the drive.
audiocd-limits-title = Not supported yet
audiocd-limit-cdtext = CD-Text, drive offset calibration and AccurateRip checks.
audiocd-limit-tracks = Data tracks are skipped. Four-channel and pre-emphasis tracks show an unsupported error.
audiocd-limit-sectors = If a sector can’t be recovered, the read fails instead of quietly filling the gap with silence.

## Settings and files guide
guide-settings-summary = Find where Kopuz keeps your library and settings, and manage them from your dotfiles or NixOS.
guide-settings-meta-desc = Where Kopuz stores your library, settings, covers, downloads and logs on Linux, macOS and Windows, and how to manage settings.toml with drop-ins, environment variables, NixOS and hjem.
settings-subtitle = Everything Kopuz knows lives in a few files you can read, back up, or keep in your dotfiles.
settings-where-title = Where things live
settings-where-desc = Your library, playlists, favorites and runtime state are in one SQLite database called kopuz.db. Your settings sit right next to it in settings.toml. Cover art and downloaded tracks go in the cache folder.
settings-row-config = Settings and database
settings-row-covers = Cover art
settings-row-offline = Downloaded tracks
settings-row-logs = Logs
settings-reset-note = If covers go missing or the library looks off, delete the cache folder and rescan. Your library and settings aren’t in there, so you won’t lose anything.
settings-edit-title = Edit settings by hand
settings-edit-desc = settings.toml is plain TOML and meant to be edited. Close Kopuz, change what you want, and it picks the changes up on the next launch.
settings-upgrade-note = Coming from an old version? On first launch Kopuz imports library.json and playlists.json into kopuz.db and keeps .json.bak copies. The old files aren’t read after that.
settings-override-title = Try a change without touching the file
settings-override-dropin = Two layers sit on top of settings.toml and win over it. The first is drop-ins: put any .toml file in a settings.d folder next to settings.toml, and Kopuz applies them in alphabetical order.
settings-override-env = The second is environment variables. Take a key from settings.toml, write it in capitals after KOPUZ_CONFIG_, and use two underscores to reach into a table. Values are read as TOML, so numbers, true and false, and lists all work, and anything else is treated as plain text.
settings-override-path = To move the settings file itself, set KOPUZ_CONFIG_PATH. KOPUZ_DB_PATH does the same for the database.
settings-nixos-title = Install on NixOS
settings-nixos-input = Using the flake is better than nix profile, because you get a proper app with an icon and a desktop entry. Add Kopuz to your flake inputs:
settings-nixos-cache = Then add the Cachix cache so you download a prebuilt build instead of compiling one, and install the package:
settings-hjem-title = Manage settings with hjem
settings-hjem-desc = Since all your settings are in settings.toml, you can link that file with hjem, either as inline text like this or generated with pkgs.formats.toml:
settings-hjem-locked = Kopuz notices the file is read-only or comes from the Nix store, and never writes to it. Anything you set there always wins and shows up grayed out in the app. Anything you leave out still works in the app as usual, and runtime state keeps saving to kopuz.db.
settings-hjem-note = If Kopuz has already run once, delete the settings.toml it made (or turn on hjem’s clobber option) so the link can take its place.
settings-debug-title = Debug builds
settings-debug-desc = If you’re working on Kopuz, debug builds use kopuz-debug.db and settings-debug.toml, so they never touch your real library.

## Logs guide
guide-logs-summary = Grab crash reports and performance traces from Settings, no terminal needed.
guide-logs-meta-desc = Send a useful Kopuz bug report. Find the logs and crash reports, record a performance trace for freezes and slowdowns, and turn on more detailed logging.
logs-subtitle = When something breaks, everything a bug report needs is in the Logs section of Kopuz’s settings. You don’t need a terminal.
logs-crash-title = Kopuz crashed
logs-crash-desc = Kopuz writes a crash report for you automatically. Open Settings, go to Logs and press Export logs. That bundles the current log, the newest crash report and the daemon’s logs into one file you can attach to an issue.
logs-slow-title = Kopuz is slow or freezes
logs-slow-1 = In the Logs settings, turn on Performance Tracing and restart Kopuz. The recorder only starts at launch, so the restart matters.
logs-slow-2 = Do the slow thing again.
logs-slow-3 = Quit Kopuz, which saves the trace properly.
logs-slow-4 = Press Open logs folder and send kopuz-trace.json, or just use Export logs.
logs-slow-note = You can look at the trace yourself on speedscope.app or ui.perfetto.dev. Things like the library scan, search, streaming, downloads and track changes show up as named steps, so it’s easy to see where the time went. Turn tracing off afterwards, since it slows things down a little and the file keeps growing.
logs-files-title = What’s in the logs folder
logs-file-latest = The log for the session that’s running now.
logs-file-old = Older sessions, saved when Kopuz starts. The last ten are kept, so restarting never wipes the run that went wrong.
logs-file-crash = Only written when Kopuz crashes. It has the error, a backtrace, the end of the log, and your app and OS versions.
logs-file-trace = The performance trace, only there when tracing is on. It’s replaced every run.
logs-where-desc = Times are in UTC, so the files sort in order. Open logs folder takes you straight there, or find it yourself:
logs-env-title = More detail from a terminal
logs-env-desc = If you start Kopuz from a terminal, KOPUZ_DEBUG=1 gives you debug-level logs for that session. KOPUZ_LOG takes the usual tracing filter syntax, so you can turn up just one part, and it wins over both KOPUZ_DEBUG and RUST_LOG.
logs-report-title = Report the bug
logs-report-desc = Say what you did, what you expected, and what happened instead, and attach the exported logs. Screenshots help a lot with anything visual.
logs-report-link = Open an issue on GitHub

## Guide groups
guides-group-general = General
guides-group-sources = Sources

## Getting started guide
guide-start-summary = Pick an app, add your music, and learn your way around.
guide-start-meta-desc = New to Kopuz? Pick the right edition for your OS, add your music folders, connect servers and streaming services, and keep Kopuz up to date.
start-subtitle = New to Kopuz? Here’s the short tour: which edition to pick, how to add your music, and where everything is.
start-apps-title = Choosing a frontend
start-apps-desc = Kopuz ships GPUI across Linux, macOS, and Windows, plus native WinUI 3 on Windows and experimental SwiftUI (macOS) and Qt (Linux and macOS) editions. Android runs a native Jetpack Compose app. Every desktop edition reads the same library database and settings, so you can switch whenever you like.
start-apps-daemon = Under the hood, the player runs as a small background service called kopuzd. The window you see talks to it, which is also why you can control Kopuz from a terminal.
start-apps-download = Get Kopuz for your device
start-music-title = Add your music
start-music-1 = Open Settings, go to Library and press Add.
start-music-2 = Pick Local folders and choose the folders that hold your music.
start-music-3 = Kopuz scans them and reads the tags and cover art. A banner at the top shows how far along it is.
start-music-note = Rescans only read files Kopuz hasn’t seen before, so adding a few albums to a big library is quick.
start-sources-title = More places to play from
start-sources-desc = Local folders are just one source. You can add as many as you want:
start-sources-files-lead = Files on another machine
start-sources-files = Play straight from a NAS or any SMB share without mounting it.
start-sources-smb-link = SMB and NAS guide
start-sources-server-lead = Your own server
start-sources-server = Jellyfin and Subsonic servers like Navidrome connect with your server address and account. Nextcloud works over WebDAV.
start-sources-nextcloud-link = Nextcloud guide
start-sources-streaming-lead = Streaming
start-sources-streaming = YouTube Music, Apple Music, Spotify, SoundCloud and Clippsly. Each one has its own guide under Sources on the guides page.
start-sources-cd-lead = CDs
start-sources-cd = On desktop, put a disc in to play it or rip it to FLAC.
start-sources-cd-link = Audio CD guide
start-switch-title = Switching between sources
start-switch-desc = Every source you add shows up in the source switcher at the top of the sidebar. A colored dot tells you if it’s online, connecting or offline. Pick one to switch to it, or press Manage sources to jump to its settings.
start-yours-title = Make it yours
start-yours-desc = Press Customize home on the Home page to reorder or hide its sections. In Settings → Appearance you can pick a theme, build your own, or let your wallpaper choose the colors.
start-yours-link = Themes and colors guide
start-updates-title = Staying up to date
start-updates-desc = On desktop, Kopuz checks for new versions and shows a banner when one is out, and it can download and install the update for you. You can turn the check off in Settings. If you installed Kopuz with a package manager like Flatpak, the AUR or Nix, it updates along with everything else.
start-updates-nightly = Want new features early? Kopuz Nightly is built from the latest code and runs alongside the regular app. On Arch it’s kopuz-nightly in the AUR.
start-help-title = When something goes wrong
start-help-desc = The Logs section in Settings can export everything a bug report needs in one file. Bring it to GitHub or the Discord and someone will take a look.
start-help-link = Logs and bug reports guide

## Themes guide
guide-themes-summary = Pick from 27 themes, make your own, or match your wallpaper with matugen or pywal.
guide-themes-meta-desc = Change how Kopuz looks. Choose one of 27 built-in themes, build your own in the theme editor, or let matugen or pywal color Kopuz from your wallpaper.
themes-subtitle = Kopuz comes with 27 built-in themes, lets you build your own, import community themes, and on desktop it can even take its colors from your wallpaper.
themes-builtin-title = Built-in themes
themes-builtin-desc = Open Settings → Appearance and pick one. There are dark ones like Gruvbox, Dracula, Nord, Catppuccin, Kanagawa Dragon, Rosé Pine, Everforest and AMOLED, and light ones like Catppuccin Latte, Rosé Pine Dawn, Everforest Light and Gruvbox Light.
themes-builtin-albumart = Album art is a special one. It takes its colors from the cover of whatever’s playing, so the whole app shifts with every album.
themes-custom-title = Make your own
themes-custom-desc = The theme editor sits right inside Settings → Appearance. Press New theme, set every color yourself and save. Your themes show up in the list next to the built-in ones. If you delete the one you’re using, Kopuz goes back to the default.
themes-live-title = Follow your wallpaper
themes-live-desc = matugen and pywal build a color scheme from your wallpaper and rewrite it every time the wallpaper changes. Pick Matugen / Pywal (live) in Settings → Appearance and Kopuz recolors itself within half a second of a new palette. No restart, and nothing to set up on their side. This one is desktop only.
themes-pywal-title = With pywal
themes-pywal-desc = Nothing to set up. Kopuz reads ~/.cache/wal/colors.json, which is where pywal already writes it, so running wal is enough:
themes-matugen-title = With matugen
themes-matugen-template = matugen has no fixed output, so it needs a template. Save this as ~/.config/matugen/templates/kopuz.json:
themes-matugen-config = Then register it in ~/.config/matugen/config.toml:
themes-matugen-note = The .default colors follow matugen’s light or dark mode, so one template covers both.
themes-palette-title = Where Kopuz looks for the palette
themes-palette-desc = First for matugen.json in Kopuz’s config folder, then for pywal’s colors.json. The settings row shows which file it found, and Choose palette lets you point it somewhere else.
themes-palette-partial = A partial palette is fine. Extra keys are ignored, and missing ones keep their default color.
themes-palette-any = Nothing here is tied to those two tools. Anything that can write that JSON file can drive the theme.
themes-palette-poll = Kopuz only watches the file while the live theme is selected.
themes-config-title = Set it from your config
themes-config-desc = The theme is just the theme key in settings.toml, so you can set it from your dotfiles, a drop-in file or an environment variable:
themes-config-link = Settings and files guide

## Plugins guide
guide-plugins-summary = Add sources from the marketplace, install plugins by hand, or write your own.
guide-plugins-meta-desc = How Kopuz plugins work. Install community plugins from the marketplace, see how the sandbox keeps them safe, install one by hand, or write your own.
plugins-subtitle = Every source in Kopuz is a plugin. The official ones come built in, and you can add more from the marketplace in one click.
plugins-kinds-title = Three kinds of plugins
plugins-kind-sandboxed-lead = Official sandboxed plugins
plugins-kind-sandboxed = Subsonic (and servers that speak it), Jellyfin, Clippsly and SoundCloud. They ship with Kopuz, update with it, and can’t be removed.
plugins-kind-native-lead = Official native plugins
plugins-kind-native = YouTube Music, Apple Music, Spotify, Nextcloud, SMB and local folders. They need things the sandbox doesn’t allow, like a browser for Spotify, a Widevine CDM or access to your files, so they’re compiled into Kopuz itself.
plugins-kind-community-lead = Community plugins
plugins-kind-community = Made by other people and kept in their own repositories. They always run in the sandbox. Some add new services, which show up in the source picker marked experimental. Others are integrations rather than libraries, like a device or a service that follows what’s playing.
plugins-install-title = Install one
plugins-install-1 = Open Settings → Marketplace.
plugins-install-2 = Browse the marketplace. Each plugin shows its version, its author and the hosts it can talk to.
plugins-install-3 = Press Install. If it adds a service, you’ll find it next to the other sources when you add one.
plugins-install-note = Press Remove to uninstall a community plugin. Official ones always stay.
plugins-safe-title = Why they’re safe to try
plugins-safe-desc = Community plugins run in a sandbox. They can’t read your files, apart from read-only folders they ask for, and they can’t open connections of their own or see your environment. Every request, redirect and connection they make is checked against the hosts listed in their manifest. They also can’t take over a service Kopuz already handles, so they never see those sources’ passwords.
plugins-safe-updates = If an update wants to reach hosts the old version couldn’t, it waits. The Plugins page lists it with the new hosts, and nothing loads until you press Update. Kopuz remembers that across restarts.
plugins-hand-title = Install one by hand
plugins-hand-desc = Put the manifest and the compiled plugin in a folder of their own inside the plugins folder, which sits next to the library database. Set KOPUZ_PLUGIN_DIR to use a different one.
plugins-hand-replace = A plugin with the same id as an official one replaces it. That’s the easy way to test a fix to an official plugin without rebuilding Kopuz. If yours doesn’t compile, the official one just keeps working.
plugins-hand-reload = Kopuz watches the folder and swaps in changed files while it runs, once they’ve stopped changing for two seconds. Anything already in progress finishes on the old version, and your sources keep their data and sign-ins.
plugins-system-title = Plugins from a package
plugins-system-desc = In the Flatpak, a plugin can ship as an extension of moe.kopuz.kopuz.Plugin, and you remove it with flatpak uninstall. Outside the Flatpak, a system package or a Nix profile can put plugins in kopuz/plugins under a data folder like /usr/share, and KOPUZ_PLUGIN_PATH adds other folders to load from. These show up as System on the Plugins page and are removed by whatever installed them.
plugins-write-title = Write your own
plugins-write-desc = A plugin is a small Rust crate built with kopuz-plugin-sdk and compiled to a WebAssembly component, plus a kopuz-plugin.toml manifest that says what it serves and which hosts it reaches. The developer docs cover the manifest, integrations, lyrics, radio and publishing to the marketplace.
plugins-write-link = Read the plugin developer docs

## Command line guide
guide-cli-summary = Control the player from a terminal or a script with kopuzctl.
guide-cli-meta-desc = Control Kopuz from the terminal with kopuzctl. Play and search, add sources, run scans from scripts, connect over a socket or TCP, and run kopuzd with systemd.
cli-subtitle = The Kopuz player runs as a daemon called kopuzd, and kopuzctl lets you control it from a terminal or a script.
cli-how-title = How it fits together
cli-how-desc = kopuzd is the actual player. The desktop app serves the same API, so every kopuzctl command also works while the window is open. The packages and the Nix build install both, and you can run kopuzd on its own with no window at all.
cli-how-versions = Keep kopuzd and kopuzctl on the same version. kopuzctl won’t talk to a daemon with a different protocol version.
cli-play-title = Playback
cli-play-desc = Search looks through the active source’s library. Pass the key it returns to play; several keys replace the queue in that order. play with no keys resumes, toggle flips between play and pause, and stop stops the music but leaves the daemon running. Seek takes an absolute position in seconds.
cli-sources-title = Sources
cli-sources-desc = The daemon knows which services exist and what each one needs. Run services to list them, or services with a name to see its fields, defaults and choices, before you add one:
cli-sources-secrets = Adding a source prints its id. Password sign-in asks for the password without showing it, and scripts can pipe it in with --password-stdin. With no username, source login starts the service’s browser sign-in on the daemon’s machine. Secrets are never taken as plain arguments or printed back.
cli-scripts-title = Jobs and scripts
cli-scripts-desc = Scans and syncs start as jobs and return straight away with a job id, so check on them with jobs. --json prints one JSON value to stdout, errors go to stderr, and a failed command exits nonzero. Requests time out after 300 seconds, which --timeout changes. --help works at every level.
cli-connect-title = Connecting
cli-connect-desc = kopuzctl finds the daemon by itself: a socket in your runtime folder on Linux, your cache folder on macOS, or a named pipe on Windows. Use --socket or KOPUZ_SOCKET to point it somewhere else, or KOPUZ_RUNTIME_DIR to move the default for the daemon, the app and kopuzctl at once.
cli-connect-tcp = To reach a daemon over the network, start it with kopuzd --listen and connect with --address. That connection isn’t encrypted and has no password, so only use it on a network you trust.
cli-systemd-title = Run it with systemd
cli-systemd-desc = On Linux there’s an optional user unit. The Nix package installs it for you. Otherwise copy packaging/systemd/kopuzd.service to ~/.config/systemd/user/ and point ExecStart at your kopuzd. Then:
cli-systemd-note = Stop the service before you open the desktop app on the same library. The unit uses your normal audio session and doesn’t open a network port.
cli-api-title = Build on the API
cli-api-desc = kopuzctl is just one client. The daemon speaks gRPC, so you can write your own in any language that supports it, with live playback events, artwork and settings.
cli-api-link = Read the daemon API docs

## Guided download picker and platform editions
dl-badge-experimental = Experimental
dl-badge-coming-soon = Coming soon
dl-get-flathub = Get it on Flathub
dl-req-linux = Works on most Linux distributions
dl-req-macos = For Macs with an M1 chip or newer
dl-req-windows = For Windows 10 and 11
dl-req-android = For Android 12 and newer
dl-steps-title = How to install
dl-step-open-file = Open the file you downloaded.
dl-linux-step-1 = On the Flathub page, choose Install.
dl-linux-step-2 = Your app store opens. Confirm the install there.
dl-linux-step-3 = Open Kopuz from your app menu.
dl-linux-help-title = Nothing opens?
dl-linux-help = Your system may not have Flatpak set up. Choose a package for your distribution under Other downloads instead.
dl-macos-step-2 = Drag Kopuz into your Applications folder.
dl-macos-step-3 = Open Kopuz from Applications.
dl-macos-help-title = macOS won’t open Kopuz?
dl-macos-help = Apple hasn’t verified the app, so macOS blocks it the first time. Close the warning, open System Settings, go to Privacy & Security, scroll down, and choose Open Anyway.
dl-windows-step-2 = Follow the installer.
dl-windows-step-3 = Open Kopuz from the Start menu.
dl-windows-help-title = Windows shows a blue warning?
dl-windows-help = The installer isn’t signed, so Windows may warn you about it. Choose More info, then Run anyway.
dl-android-step-1 = On the Google Play page, tap Install.
dl-android-step-2 = Open Kopuz.
dl-others = Other downloads
dl-file-swiftui = Native macOS app, experimental (.dmg)
dl-file-qt-linux = Qt app, experimental (.AppImage)
dl-file-qt-macos = Qt app, experimental (.dmg)
install-nix-qt = Experimental Qt frontend:
dl-file-win-arm = Windows on ARM, such as Snapdragon PCs (.exe)
dl-file-win-classic = Classic app (.exe)
dl-file-win-classic-msi = Classic app (.msi)
dl-all-releases = All versions on GitHub
install-appimage-gpui-desc = Download the AppImage from the picker above, mark it executable, and run it on any modern x86_64 Linux distro with Vulkan.
install-appimage-gpui-note = System tray support requires an appindicator library (such as libayatana-appindicator) on your desktop.

## Additional codebase features
source-audiocd = Audio CDs
features-source-audiocd = Audio CDs
feat-audiocd-title = Audio CDs
feat-audiocd-desc = Play audio CDs directly from an optical drive and rip discs to tagged FLAC with MusicBrainz metadata and cover art.
feat-cast-title = AirPlay and Google Cast
feat-cast-desc = Switch output devices on the fly or stream audio to AirPlay and Google Cast receivers on your local network directly from the output picker.
feat-sleep-title = Sleep timer
feat-sleep-desc = Stop playback automatically after a set number of minutes or at the end of the current track, managed in the daemon so it survives closing the window.
feat-video-title = Music videos
feat-video-desc = Toggle between the audio track and its music video on supported sources right inside Now Playing.
feat-frontends-title = Native frontends
feat-frontends-desc = Choose the shell that fits your desktop — GPUI across Linux, macOS, and Windows, native WinUI 3 on Windows, SwiftUI (experimental) on macOS, and Qt (experimental) on Linux and macOS — all backed by the same kopuzd daemon and library.
feat-plugins-title = Sandboxed plugins and Marketplace
feat-plugins-desc = Install WebAssembly plugins and community themes from the built-in Marketplace with one click. Plugins run in a strict Wasmtime sandbox with access only to the hosts declared in their manifest.
feat-hub-title = Kopuz Account sync and Jam
feat-hub-desc = Optionally sync favorites, play counts, sources, themes, settings, and compatible Marketplace plugins across devices with an end-to-end encrypted recovery key, enable remote control between your devices, or host a Jam on a self-hosted Kopuzer server.
install-source-title = Build from source
install-source-desc = Clone the repository and follow the platform build instructions on the wiki to compile kopuzd, kopuzctl, and any desktop or Android frontend yourself.
install-source-link = Building from source on the wiki
hero-desc-short = Local files, NAS shares, self-hosted servers, and streaming accounts in one fast Rust app.
hero-cta-all = All downloads
showcase-tab-gpui = GPUI
showcase-tab-winui = Windows (WinUI)
showcase-tab-swiftui = macOS (SwiftUI)
showcase-tab-qt = Qt
showcase-cap-gpui = Cross-platform GPU-rendered app for Linux, macOS, and Windows.
showcase-cap-winui = Native Windows 10/11 app built with WinUI 3.
showcase-cap-swiftui = Native macOS app built with SwiftUI, experimental.
showcase-cap-qt = Native Qt Quick frontend for KDE Plasma, Wayland, and Hyprland, experimental.
install-macos-gatekeeper = If macOS blocks an unsigned .dmg:
