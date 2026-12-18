//! @explain @contract @purpose @coupled XPBDの並列方式の計測の報告の行の見出しと、一刻みの合計の区間名。
//! 見出しは行の種類を決める語であり、読む側は見出しで行を選んでから鍵の値を読む。片側だけ動くと、その種類の行が
//! 1本も読まれないまま「区間が無い」という失敗になる。区間名は積む側(blitz_render)と読む側(xtask)がアプリの報告を介して結ぶ。

use super::文言の契約;

const 出す側: &str = "crates/blitz_app/src/reports/xpbd並列方式の計測/lines.rs";
const 読む側: &str = "xtask/src/xpbdソルバーの計測/parse/observation.rs";
const 両側: &[&str] = &[出す側, 読む側];

pub(super) const 文言一覧: [文言の契約; 7] = [
    文言の契約 {
        文言: "XPBD並列方式計測",
        現れるファイル一覧: 両側,
    },
    文言の契約 {
        文言: "XPBD検証", 現れるファイル一覧: 両側
    },
    文言の契約 {
        文言: "XPBD再現性", 現れるファイル一覧: 両側
    },
    文言の契約 {
        文言: "XPBD収束", 現れるファイル一覧: 両側
    },
    文言の契約 {
        文言: "XPBDのCPU参照との差",
        現れるファイル一覧: 両側,
    },
    文言の契約 {
        文言: "XPBD資源", 現れるファイル一覧: 両側
    },
    文言の契約 {
        文言: "XPBDの一刻みの合計",
        現れるファイル一覧: &["crates/blitz_render/src/vulkan/xpbd計測の資源/パスの名前.rs", "xtask/src/xpbdソルバーの計測/intervals.rs"],
    },
];
