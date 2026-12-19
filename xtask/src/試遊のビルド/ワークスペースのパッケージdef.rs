//! @explain @contract ワークスペースのパッケージ: `cargo metadata` が答えた1つのパッケージについて、名前と版・ワークスペースのメンバーか・実行ファイルの名前・解決した通常の依存を持つ値。
//!
//! 通常の依存とは、開発用の依存(`dev`)とビルド用の依存(`build`)を除いた、そのパッケージのライブラリが使う直接の依存のことである。任意の依存は、`--all-features` で有効になっているため含まれる。

use super::解決したパッケージdef::解決したパッケージ;

pub(super) struct ワークスペースのパッケージ {
    識別: 解決したパッケージ,
    メンバーか: bool,
    実行ファイルの名前list: Vec<String>,
    通常の依存list: Vec<解決したパッケージ>,
}

impl ワークスペースのパッケージ {
    pub(super) fn new(識別: 解決したパッケージ, メンバーか: bool, 実行ファイルの名前list: Vec<String>, 通常の依存list: Vec<解決したパッケージ>) -> Self {
        Self {
            識別,
            メンバーか,
            実行ファイルの名前list,
            通常の依存list,
        }
    }

    pub(super) fn 識別(&self) -> &解決したパッケージ {
        &self.識別
    }

    pub(super) fn メンバーか(&self) -> bool {
        self.メンバーか
    }

    pub(super) fn 実行ファイルを持つか(&self, 名前: &str) -> bool {
        self.実行ファイルの名前list.iter().any(|実行ファイルの名前| 実行ファイルの名前 == 名前)
    }

    pub(super) fn 通常の依存list(&self) -> &[解決したパッケージ] {
        &self.通常の依存list
    }
}
