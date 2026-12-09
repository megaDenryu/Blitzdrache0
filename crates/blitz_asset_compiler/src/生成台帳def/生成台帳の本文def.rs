//! 生成台帳の本文: 台帳1枚のテキストそのものを表す型。組み立てと解析をこの型のメソッドで閉じ、
//! 形式を知らない文字列が台帳として出入りすることを防ぐ。
//!
//! 1行目に形式宣言(形式名とリリースバージョンと開発バージョン)、続けて見出しの4行、その後にチャンク1つにつき1行、
//! 最後に世界に1つ置くアセット1つにつき1行を置く。欄の文言をこのモジュールへ集め、
//! 組み立てる側の`build`と解析する側の`parse`が同じ文字列を見る。
//!
//! 世界に1つ置くアセットの行を見出しでなく行として持つのは、見出しが食い違う台帳が記録を全部捨てるためである。
//! 見出しへ入れると、人物を1つ直すたびに全チャンクを焼き直す。行にすれば、人物が変わると台帳のバイト列(公開完了印)だけが変わる。
//! 解析はこの行を形だけ確かめて受け入れ、焼き直しの判定には使わない。
//!
//! テキストにするのは、増分が効かなかったときに人が台帳を開いて原因を読めるようにするためである。

#[path = "生成台帳の本文def/build.rs"]
mod build;
#[path = "生成台帳の本文def/parse.rs"]
mod parse;

use std::collections::BTreeMap;

use blitz_engine::{アセットID, チャンク座標};

use super::error::生成台帳の読み書きError;
use super::heading::生成台帳の見出し;
use super::内容ハッシュdef::内容ハッシュ;

pub(super) const 形式名: &str = "blitz_generation_ledger";
pub(super) const リリースバージョン: u32 = 0;
pub(super) const 開発バージョン: u32 = 2;
pub(super) const 種の欄: &str = "seed";
pub(super) const 種を持たないときの文字列: &str = "none";
pub(super) const 生成器のバージョンの欄: &str = "generator_version";
pub(super) const 生成器の実行ファイルの欄: &str = "generator_image";
pub(super) const 焼き方の指定の欄: &str = "bake_options";
pub(super) const チャンクの欄: &str = "chunk";
pub(super) const 世界に1つ置くアセットの欄: &str = "world_asset";

/// テキスト1枚が表す台帳の中身。解析が返し、生成台帳がそのまま自分の中身として受け取る。
pub(crate) struct 台帳のテキストが表す中身 {
    pub(crate) 見出し: 生成台帳の見出し,
    pub(crate) チャンクごとの内容ハッシュ: BTreeMap<チャンク座標, 内容ハッシュ>,
}

#[repr(transparent)]
pub(crate) struct 生成台帳の本文(String);

/// 形式宣言の2つ目以降の欄(リリースバージョンと開発バージョン)の文字列。書く側と読む側が同じ1つを見る。
fn 読み書きするバージョンの欄() -> String {
    format!("{リリースバージョン} {開発バージョン}")
}

impl 生成台帳の本文 {
    pub(crate) fn 組み立てる(
        見出し: 生成台帳の見出し, チャンクごとの内容ハッシュ: &BTreeMap<チャンク座標, 内容ハッシュ>, 世界に1つ置くアセットごとの内容ハッシュ: &BTreeMap<アセットID, 内容ハッシュ>
    ) -> Self {
        Self(build::台帳のテキストを組み立てる(見出し, チャンクごとの内容ハッシュ, 世界に1つ置くアセットごとの内容ハッシュ))
    }

    /// ファイルから読んだ文字列を本文として受け取る。形式の検査は`try_解析する`が行うため、ここでは形を問わない。
    pub(crate) fn from読み取った文字列(文字列: String) -> Self {
        Self(文字列)
    }

    pub(crate) fn try_解析する(&self) -> Result<台帳のテキストが表す中身, 生成台帳の読み書きError> {
        parse::try_台帳のテキストを解析する(&self.0)
    }

    /// 書き出す側だけが文字列へ戻す。ファイルへ書く1箇所のためのメソッドである。
    pub(crate) fn 文字列(&self) -> &str {
        &self.0
    }
}
