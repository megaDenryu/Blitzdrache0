//! @explain @purpose @contract @see 目録の形式のバージョン: 目録のファイルの形式の、リリースバージョンと開発バージョンの組。読み書きするバージョンは、このクレートの定数1つだけが持つ(契約B5)。
//! `blitz_form_version_json` は `blitz_editor_core` に依存するので使えず、組をこのクレートで持つ。目録のファイルの形を変えたら、どんな変更でも開発バージョンを1つ上げ、前の開発バージョンを読む型も移行も書かない。
//! 注意: この型の形を変えると、前の形式のファイルを「形式のバージョンが合わない」と言えなくなり、「壊れている」として読むことになる。
//! 参照: `~/.claude/規約/保存するデータの形式の版.md`、`.claude/規約/保存の形のバージョン.md`。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

/// @proof 目録の形式のバージョンとは、目録のファイルの形式の、リリースバージョンと開発バージョンの組のことである。比較時はリリースバージョンを先に、同じなら開発バージョンを比べる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct 目録の形式のバージョン {
    リリースバージョン: u32,
    開発バージョン: u32,
}

impl M不変Data for 目録の形式のバージョン {}
impl MValueObject for 目録の形式のバージョン {}

impl 目録の形式のバージョン {
    /// @contract このプログラムが読み書きする目録の形式のバージョン。読むときは、これと同じバージョンのファイルだけを読む。
    pub const 読み書きするバージョン: Self = Self {
        リリースバージョン: 0, 開発バージョン: 1
    };

    pub const fn リリースバージョン(&self) -> u32 {
        self.リリースバージョン
    }

    pub const fn 開発バージョン(&self) -> u32 {
        self.開発バージョン
    }
}
