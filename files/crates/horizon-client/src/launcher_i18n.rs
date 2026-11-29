//! 启动器界面的中文文案：按英文原文查表替换。
//!
//! 启动器（`ha_launcher`）里的界面文字是直接写死的英文字面量，没有走游戏内的
//! `lang/<code>.json` 那套翻译。这里在文字绘制的最底层（`Ui::text_line` /
//! `Ui::measure`）按原文查表：命中就换成中文，没命中的原样显示英文。
//!
//! 词表在 `crates/horizon-client/assets/lang/zh_cn_launcher.json`，
//! 键是界面里的英文原文，值是中文。想补词条直接加进去即可。
use std::{collections::HashMap, sync::OnceLock};

/// 英文原文 → 中文。
static TABLE: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();

fn table() -> &'static HashMap<&'static str, &'static str> {
    TABLE.get_or_init(|| {
        let raw = include_str!("../assets/lang/zh_cn_launcher.json");
        match serde_json::from_str::<HashMap<String, String>>(raw) {
            Ok(parsed) => parsed
                .into_iter()
                .map(|(k, v)| {
                    let k: &'static str = Box::leak(k.into_boxed_str());
                    let v: &'static str = Box::leak(v.into_boxed_str());
                    (k, v)
                })
                .collect(),
            Err(error) => {
                eprintln!("Starling: zh_cn_launcher.json 解析失败，界面保持英文：{error}");
                HashMap::new()
            }
        }
    })
}

/// 是否把界面换成中文。默认开启；`STARLING_UI_LANG=en` 可以关掉，方便对照原文。
pub fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        match std::env::var("STARLING_UI_LANG") {
            Ok(value) => !value.eq_ignore_ascii_case("en"),
            Err(_) => true,
        }
    })
}

/// 查表；没命中就原样返回。
pub fn localize<'a>(text: &'a str) -> &'a str {
    if !enabled() || text.is_empty() {
        return text;
    }
    table().get(text).copied().unwrap_or(text)
}
