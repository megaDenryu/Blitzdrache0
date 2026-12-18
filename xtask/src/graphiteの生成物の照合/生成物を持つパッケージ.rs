//! @explain @purpose Graphiteの生成物を持つパッケージの一覧と、照合の対象との突き合わせ。受け取るのは走査した原文の一覧、返すのは照合の対象に無いパッケージの並びである。
//!
//! 照合の対象はパッケージの宣言の依存の行から選ぶため、書き方の読み落としで対象が0件のまま成功しうる。それを止めるため、
//! `cargo xtask conform` が見出しと生成元の宣言の結び付きで生成物と認めたファイル(`Graphiteの生成物の振り分け`)を持つパッケージが、
//! 対象の一覧に全部入っていることを確かめる。生成物の見分けは conform と同じ型に任せ、ここでは判定しない。
//! 生成物の属するパッケージは、パスの中で最初に現れる `src` の手前までとする。生成物は生成元の宣言が `include!` で取り込むため、
//! パッケージの `src` の下に置かれるからである。ファイルシステムには問い合わせない。

use std::path::{Path, PathBuf};

use crate::conform::graphiteのコード::Graphiteの生成物の振り分け;
use crate::conform::走査した原文の一覧::{斜線で揃えたパス, 走査した原文List};

/// @explain ソースの根のディレクトリの名前。この手前までがパッケージのディレクトリである。
const ソースの根: &str = "src";

pub(crate) struct 生成物を持つパッケージList {
    パッケージ一覧: Vec<PathBuf>,
}

impl 生成物を持つパッケージList {
    pub(crate) fn from原文一覧(原文一覧: &走査した原文List) -> Self {
        let mut パッケージ一覧: Vec<PathBuf> = Graphiteの生成物の振り分け::from原文一覧(原文一覧).生成物list().iter().filter_map(|生成物| 属するパッケージ(生成物)).collect();
        パッケージ一覧.sort();
        パッケージ一覧.dedup();
        Self { パッケージ一覧 }
    }

    /// @explain 生成物を持つのに照合の対象の一覧に無いパッケージ。空なら、生成物を持つパッケージは全部照合される。
    pub(crate) fn 照合の対象に無いパッケージ一覧(&self, 対象一覧: &[PathBuf]) -> Vec<PathBuf> {
        let 対象の表記一覧: Vec<斜線で揃えたパス> = 対象一覧.iter().map(|対象| 斜線で揃えたパス::fromパス(対象)).collect();
        self.パッケージ一覧.iter().filter(|パッケージ| !対象の表記一覧.contains(&斜線で揃えたパス::fromパス(パッケージ))).cloned().collect()
    }

    pub(crate) fn 件数(&self) -> usize {
        self.パッケージ一覧.len()
    }
}

// @explain パスの中で最初に現れる `src` の手前までを、そのファイルが属するパッケージのディレクトリとする。`src` を含まないパスは無しである。
fn 属するパッケージ(生成物: &Path) -> Option<PathBuf> {
    let 部品一覧: Vec<_> = 生成物.components().collect();
    let 根の位置 = 部品一覧.iter().position(|部品| 部品.as_os_str() == ソースの根)?;
    Some(部品一覧[..根の位置].iter().collect())
}
