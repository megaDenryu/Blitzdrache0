//! @explain 1つのRustのファイルが占めるモジュールの位置。そのファイルが本体になっているモジュールと、
//! そのモジュールが子を置くディレクトリの組である。
//!
//! 経路の解決の起点(`self`と`super`が指す先、`crate`が指すクレートの根)を、この型が答える。

use std::path::{Path, PathBuf};

use super::モジュールのディレクトリdef::{モジュールのディレクトリ, モジュールの本体の語幹か};

/// @external クレートの根のディレクトリの名前。`crate::`から始まる経路の起点であり、Cargoの既定の配置に従う。
const クレートの根のディレクトリ名: &str = "src";

pub struct モジュールの位置 {
    定義ファイル: PathBuf,
    子のモジュールのディレクトリ: PathBuf,
}

impl モジュールの位置 {
    pub fn from定義ファイル(定義ファイル: &Path) -> Self {
        Self {
            定義ファイル: 定義ファイル.to_path_buf(),
            子のモジュールのディレクトリ: calc子のモジュールのディレクトリ(定義ファイル),
        }
    }

    /// @explain このモジュールの木に属するファイルか。本体のファイル自身と、子のモジュールのディレクトリの配下が属する。
    pub fn この木の中のファイルか(&self, パス: &Path) -> bool {
        パス == self.定義ファイル || パス.starts_with(&self.子のモジュールのディレクトリ)
    }

    /// @explain `self`が指す先。このファイルのモジュールが子のモジュールを置くディレクトリである。
    pub fn 自分のモジュールのディレクトリ(&self) -> モジュールのディレクトリ {
        モジュールのディレクトリ::fromパス(&self.子のモジュールのディレクトリ)
    }

    /// @explain `crate`が指す先。`src`という名前の最も近い祖先のディレクトリをクレートの根とする。
    pub fn クレートの根のディレクトリ(&self) -> Option<モジュールのディレクトリ> {
        self.定義ファイル
            .ancestors()
            .find(|祖先| 祖先.file_name().and_then(|名前| 名前.to_str()) == Some(クレートの根のディレクトリ名))
            .map(モジュールのディレクトリ::fromパス)
    }
}

/// @external `x/mod.rs`の子は`x/`配下であり、`x/y.rs`の子は`x/y/`配下である。Rustのモジュールの書き方に従う。
fn calc子のモジュールのディレクトリ(定義ファイル: &Path) -> PathBuf {
    let 親 = 定義ファイル.parent().unwrap_or(Path::new("")).to_path_buf();
    let Some(語幹) = 定義ファイル.file_stem().and_then(|語幹| 語幹.to_str()) else {
        return 親;
    };
    if モジュールの本体の語幹か(語幹) {
        return 親;
    }
    親.join(語幹)
}
