//! Bilingual (English / Chinese) localization.
//!
//! Language selection order:
//!   1. `YTUI_MUSIC_LANG` environment variable (`en`, `zh`, `zh-CN`, `zh-Hans`,
//!      `Chinese`, `中文`, ...; anything starting with `zh` -> Chinese).
//!   2. `lang` in config.json, either `Constants.lang` or top-level `lang`.
//!   3. Default: English.
//!
//! `t(key)` returns a `&'static str`; unknown keys fall back to the key itself.

use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Zh,
}

impl Default for Lang {
    fn default() -> Self {
        Lang::En
    }
}

impl Lang {
    pub fn parse(input: &str) -> Lang {
        let value = input.trim().to_ascii_lowercase().replace('_', "-");
        match value.as_str() {
            "zh" | "zh-cn" | "zh-hans" | "zh-sg" | "zh-tw" | "zh-hk" | "zh-hant" | "zh-mo"
            | "cn" | "chinese" | "中文" | "汉语" | "漢語" => Lang::Zh,
            _ => {
                if value.starts_with("zh") {
                    Lang::Zh
                } else {
                    Lang::En
                }
            }
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Zh => "zh",
        }
    }
}

static LANG: OnceLock<Lang> = OnceLock::new();

pub fn current_lang() -> Lang {
    *LANG.get_or_init(compute_lang)
}

fn compute_lang() -> Lang {
    // 1) environment override
    if let Ok(val) = std::env::var("YTUI_MUSIC_LANG") {
        if !val.trim().is_empty() {
            return Lang::parse(&val);
        }
    }

    // 2) config.json
    if let Some(val) = lang_from_config() {
        if !val.trim().is_empty() {
            return Lang::parse(&val);
        }
    }

    // 3) default
    Lang::En
}

fn lang_from_config() -> Option<String> {
    let config_dir = crate::ConfigContainer::get_config_dir()?;
    let config_path = config_dir.join(crate::CONFIG_FILE_NAME);
    let text = std::fs::read_to_string(config_path).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;

    // `Constants.lang`, top-level `lang`, or `Language`
    if let Some(lang) = value
        .get("Constants")
        .and_then(|c| c.get("lang"))
        .and_then(|v| v.as_str())
    {
        return Some(lang.to_string());
    }
    if let Some(lang) = value.get("lang").and_then(|v| v.as_str()) {
        return Some(lang.to_string());
    }
    if let Some(lang) = value.get("Language").and_then(|v| v.as_str()) {
        return Some(lang.to_string());
    }
    None
}

pub fn t(key: &'static str) -> &'static str {
    let lang = current_lang();
    for (k, en, zh) in TRANSLATIONS {
        if *k == key {
            return match lang {
                Lang::En => en,
                Lang::Zh => zh,
            };
        }
    }
    key
}

/// Translate a sidebar entry by index.
pub fn sidebar_label(index: usize) -> &'static str {
    match index {
        0 => t("sidebar.trending"),
        1 => t("sidebar.youtube_community"),
        2 => t("sidebar.liked"),
        3 => t("sidebar.saved"),
        4 => t("sidebar.following"),
        5 => t("sidebar.search"),
        _ => "",
    }
}

/// (key, english, simplified-chinese)
static TRANSLATIONS: &[(&str, &str, &str)] = &[
    // ---- window titles ----
    ("title.status", "status", "状态"),
    ("title.search", "Search ", "搜索 "),
    ("title.music", "Music ", "音乐 "),
    ("title.playlist", "Playlist ", "播放列表 "),
    ("title.artist", "Artist ", "艺人 "),
    ("title.shortcut", "Shortcut ", "快捷键 "),
    // ---- table columns ----
    ("col.title", "Title", "标题"),
    ("col.artist", "Artist", "艺人"),
    ("col.length", "Length", "时长"),
    ("col.num", "#", "#"),
    ("col.name", "Name", "名称"),
    ("col.creator", "Creator", "创建者"),
    // ---- sidebar ----
    ("sidebar.trending", "Trending", "热门"),
    ("sidebar.youtube_community", "Youtube Community", "YouTube 社区"),
    ("sidebar.liked", "Liked songs", "我喜欢的歌"),
    ("sidebar.saved", "My playlist", "我的播放列表"),
    ("sidebar.following", "Following", "关注"),
    ("sidebar.search", "Search", "搜索"),
    ("sidebar.youtube_community_charts", "Youtube Music Global Charts", "YouTube 全球排行榜"),
    // ---- bottom controls ----
    ("bottom.play_some_music", ">> Play some Music <<", ">> 播放音乐 <<"),
    ("bottom.playing", "playing", "播放中"),
    ("bottom.paused", "paused", "已暂停"),
    ("bottom.repeat_all", "repeat-all", "列表循环"),
    ("bottom.repeat_one", "repeat-one", "单曲循环"),
    ("bottom.suffle", "suffle", "随机播放"),
    ("bottom.vol", "Vol", "音量"),
    // ---- status bar ----
    ("status.download_started", "Download started..", "下载已开始.."),
    ("status.volume_error", "Volume error..", "音量错误.."),
    ("status.processing", "Processing..", "处理中.."),
    ("status.nothing_selected", "Nothing selected..", "未选中任何项.."),
    ("status.success", "Success..", "成功.."),
    ("status.fetch_error", "Fetch error..", "获取失败.."),
    ("status.result_end", "Result end..", "已到结尾.."),
    ("status.retrying", "Retrying..", "重试中.."),
    ("status.fetch_playlist", "Fetch playlist..", "获取播放列表.."),
    ("status.fetch_artists", "Fetch artists..", "获取艺人.."),
    ("status.fetch_music", "Fetch music..", "获取音乐.."),
    ("status.playing", "Playing...", "播放中..."),
    ("status.playing_short", "Playing..", "播放中.."),
    ("status.playback_error", "Playback error..", "播放错误.."),
    ("status.paused", "Paused..", "已暂停.."),
    ("status.removed", "Removed..", "已移除.."),
    ("status.removed_dots", "Removed...", "已移除..."),
    ("status.err_removing", "Err removing..", "移除失败.."),
    ("status.added", "Added..", "已添加.."),
    ("status.added_dots", "Added...", "已添加..."),
    ("status.err_adding", "Err adding..", "添加失败.."),
    // ---- popups ----
    ("popup.error", "Error", "错误"),
    (
        "popup.force_quit",
        "Some download are in progress. Press this shortcut with ALT key to force quit",
        "有下载正在进行。按住 ALT 键再按此快捷键可强制退出",
    ),
    ("popup.downloading", "Downloading...", "下载中..."),
    (
        "popup.download_progress",
        "Download of {} have an eye on your Music folder",
        "正在下载 {}，请留意你的音乐文件夹",
    ),
    ("popup.info", "Info!", "信息"),
    ("popup.music_url", "Music url: https://youtu.be/", "音乐链接： https://youtu.be/"),
    ("popup.playlist_url", "Playlist url: https://youtu.be/playlist?list=", "播放列表链接： https://youtu.be/playlist?list="),
    // ---- config diagnostics ----
    ("config.cannot_get_config", "Cannot get config file. Use default config? [yes/no]", "无法获取配置文件。是否使用默认配置？ [yes/no]"),
    ("config.valid_config_required", "A valid config is required for startup. Exiting..", "启动需要有效配置，退出.."),
    ("config.valid_storage_required", "A valid storage is required for startup. Exiting..", "启动需要有效存储，退出.."),
    ("config.decode_error", "Error while decoding the config file content. Erro: {}", "解析配置文件内容出错。错误: {}"),
    ("config.open_failed", "Unable to open config file from {}. Error: {}", "无法从 {} 打开配置文件。错误: {}"),
    ("config.invalid_format", "Invalid format of config file. Deserialize message: {}", "配置文件格式无效。反序列化信息: {}"),
    ("config.unable_open_write", "Unable to open config file for write. Error: {}", "无法打开配置文件以写入。错误: {}"),
    ("config.unable_write", "unable to write config to file. Error: {}", "无法写入配置文件。错误: {}"),
    ("config.config_dir_env", "YTUI_MUSIC_CONFIG_DIR environment variable is set. Using it...", "已设置 YTUI_MUSIC_CONFIG_DIR 环境变量，使用它..."),
    ("config.cannot_get_config_dir", "Cannot get you configuration directory to where to config of Ytui will be stored.", "无法获取用于存放 ytui 配置的配置目录。"),
    ("config.no_audio_dir", "Ytui was unable to find the audio directory.You can try re-run by setting {} variable or downloading the template config file.", "ytui 找不到音频目录。你可以重新运行并设置 {} 环境变量，或下载模板配置文件。"),
    ("config.db_open_failed", "Cannot create connection to storage db. Error: {}", "无法连接存储数据库。错误: {}"),
    ("config.db_table_failed", "Cannot initlize required table in newly created database. Error: {}", "无法在新建数据库中初始化所需数据表。错误: {}"),
    ("config.mpv_path_invalid", "Config Error: Mpv config path defined in `MpvOptions{ config_path }` should point to valid file path", "配置错误：`MpvOptions{ config_path }` 指定的 mpv 配置路径应指向有效文件路径"),
    ("config.mpv_dir_invalid", "The directory directory defined in config to locate mpv option cannot be found", "配置中用于定位 mpv 选项的目录不存在"),
    ("config.mpv_dir_hint", "Note: `config_path` must be a path to directory where mpv.conf file is located", "注意：`config_path` 必须是包含 mpv.conf 的目录路径"),
    ("config.mpv_write_failed", "Cannot write default mpv options. Error: {}", "无法写入默认 mpv 选项。错误: {}"),
    ("config.mpv_open_failed", "Cannot open file {} to write mpv default options. Error: {}", "无法打开文件 {} 以写入 mpv 默认选项。错误: {}"),
    ("config.download_path_invalid", "Music download path as defined in `Downloads{path}` must point to valid directory", "`Downloads{path}` 中定义的音乐下载路径必须指向有效目录"),
    ("config.download_path_warn", "On download you may not save the downloaded file or mat crash with some error.", "下载时可能无法保存文件，或因错误崩溃。"),
    ("config.continue", "Continue...", "继续..."),
    // ---- fetcher diagnostics ----
    ("fetcher.fav_music_prepare", "Error preparing select statement for favourates music. Error: {}", "准备收藏音乐查询语句失败。错误: {}"),
    ("fetcher.fav_music_results", "Cannot get results of favourates music. Error: {}", "无法获取收藏音乐结果。错误: {}"),
    ("fetcher.fav_playlist_prepare", "Error preparing select statement for favourates playlist. Error: {}", "准备收藏播放列表查询语句失败。错误: {}"),
    ("fetcher.fav_playlist_results", "Cannot get results of favourates music. Error: {}", "无法获取收藏播放列表结果。错误: {}"),
    ("fetcher.fav_artist_prepare", "Error preparing select statement for favourates artist. Error: {}", "准备收藏艺人查询语句失败。错误: {}"),
    ("fetcher.fav_artist_results", "Cannot get results of favourates artist. Error: {}", "无法获取收藏艺人结果。错误: {}"),
    // ---- CLI ----
    ("cli.author", "Author(s)", "作者"),
    ("cli.version", "version", "版本"),
    ("cli.updating", "Updating ytui-music to latest version....", "正在将 ytui-music 更新到最新版本...."),
    ("cli.enter_download_path", "Enter path to store updated binary", "请输入保存更新后二进制文件的路径"),
    ("cli.will_store", "Latest version of ytui-music will be store in {}.", "最新版本的 ytui-music 将保存到 {}。"),
    ("cli.downloading_binary", "Downloading binary. Please wait...", "正在下载二进制文件，请稍候..."),
    ("cli.update_failed", "Cannot update ytui-music to latest version du to previous error.", "由于之前的错误，无法将 ytui-music 更新到最新版本。"),
    ("cli.report_issue", "To report this problem, you can file this issue in https://github.com/sudipghimire533/ytui-music/issues/", "如需反馈此问题，请在 https://github.com/sudipghimire533/ytui-music/issues/ 提交 issue"),
    ("cli.cannot_write", "Cannot write ytui-music to destination. Update failed..", "无法写入目标位置，更新失败。"),
    ("cli.update_success", "Update sucess. Set executable permission if needed.", "更新成功。如有需要请设置可执行权限。"),
    ("cli.delete_config_unimplemented", "This function is currently unimplented.", "此功能当前尚未实现。"),
    ("cli.delete_config_hint", "You may try to manually delete config.json and mpv.conf file under ytui_music directory in config directory", "你可以尝试手动删除配置目录下 ytui_music 目录中的 config.json 和 mpv.conf 文件"),
    ("cli.delete_db_unimplemented", "This function is currently unimplented.", "此功能当前尚未实现。"),
    ("cli.delete_db_hint", "You may try to manually delete storage.db3 file under ytui_music directory in config directory", "你可以尝试手动删除配置目录下 ytui_music 目录中的 storage.db3 文件"),
];


/// Minimal runtime template renderer: `{{`/`}}` are escaped braces, `{name}` is
/// replaced by the matching value. Unknown names are left untouched.
pub fn render_named<S: AsRef<str>>(template: &str, args: &[(&str, S)]) -> String {
    let mut s = template.replace("{{", "\u{1}").replace("}}", "\u{2}");
    for (name, value) in args {
        s = s.replace(&format!("{{{}}}", name), value.as_ref());
    }
    s.replace('\u{1}', "{").replace('\u{2}', "}")
}

/// Convenience: translate `key` then `render_named`.
pub fn tf<S: AsRef<str>>(key: &'static str, args: &[(&str, S)]) -> String {
    render_named(t(key), args)
}

/// Convenience: translate `key` then replace a single `{}` placeholder.
pub fn t1(key: &'static str, value: &str) -> String {
    t(key).replace("{}", value)
}

/// Convenience: translate `key` then replace two `{}` placeholders in order.
pub fn t2(key: &'static str, a: &str, b: &str) -> String {
    t(key).replacen("{}", a, 1).replacen("{}", b, 1)
}
