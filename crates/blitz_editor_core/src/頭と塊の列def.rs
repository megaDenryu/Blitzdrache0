//! 種類が層3へ渡す保存の内容の2つ目の形である、頭と、識別子の付いた塊の列の組。容れ物の形式の書き方と読み方は種類によらず、この型と下のファイルが持つ。
//! 層3では、頭や塊のバイト列を編集ファイルの内容として解析しない。同じ識別子の塊は中身も同じであることを種類が守り、層3は中身を比べず、識別子で件に新しく書く塊と目録を決める。列の中に同じ識別子が何度出てもよい。
//! 書き方は `件を1つだけ持つ容れ物` と `書く件` が持つ。末尾へ足した件は、バッファを書き出した後に `sync_all` でディスクへ届ける。
//! `容れ物の読み手` はメモリ上のバイト列か開いたファイルから、最後に採った件の目録が指す塊と、そこまでに書かれた全識別子を返す。
//! 参照: `_doc/設計/モデル編集の保存と開く速さ/開く読み方の実装の設計.md`「判断1」「判断5」。

#[path = "頭と塊の列def/ファイル内の範囲def.rs"]
mod ファイル内の範囲def;
#[path = "頭と塊の列def/件のreaderrordef.rs"]
mod 件のreaderrordef;
#[path = "頭と塊の列def/件の本体def.rs"]
mod 件の本体def;
#[path = "頭と塊の列def/件の本体の読み手def.rs"]
mod 件の本体の読み手def;
#[path = "頭と塊の列def/件の構造def.rs"]
mod 件の構造def;
#[path = "頭と塊の列def/件の構造の列def.rs"]
mod 件の構造の列def;
#[path = "頭と塊の列def/件の頭def.rs"]
mod 件の頭def;
#[path = "頭と塊の列def/件を1つだけ持つ容れ物def.rs"]
mod 件を1つだけ持つ容れ物def;
#[path = "頭と塊の列def/前の件の塊を読む.rs"]
mod 前の件の塊を読む;
#[path = "頭と塊の列def/塊の位置def.rs"]
mod 塊の位置def;
#[path = "頭と塊の列def/塊の表の組def.rs"]
mod 塊の表の組def;
#[path = "頭と塊の列def/容れ物の読み元def.rs"]
mod 容れ物の読み元def;
#[path = "頭と塊の列def/容れ物の読み手def.rs"]
mod 容れ物の読み手def;
#[cfg(test)]
#[path = "頭と塊の列def/容れ物の読み手足場tests.rs"]
mod 容れ物の読み手足場tests;
#[path = "頭と塊の列def/書く件def.rs"]
mod 書く件def;
#[path = "頭と塊の列def/範囲の読み手def.rs"]
mod 範囲の読み手def;
#[path = "頭と塊の列def/読んだ件def.rs"]
mod 読んだ件def;

use blitz_design::{MValueObject, M不変Data};

use crate::{容れ物のreadError, 容れ物の見出し, 容れ物の読み込み結果, 識別子の付いた塊};
use 件のreaderrordef::読み元の入出力を含む容れ物のreadError;
pub(crate) use 件を1つだけ持つ容れ物def::件を1つだけ持つ容れ物;
use 容れ物の読み元def::{ファイルの読み元, メモリの読み元};
use 容れ物の読み手def::容れ物の読み手;
pub(crate) use 書く件def::書く件;

/// 頭と塊の列とは、容れ物で書く種類が渡す、頭のバイト列と、識別子の付いた塊の列の組のことであり、層3の保存の内容の2つ目の形である。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 頭と塊の列 {
    頭: Vec<u8>,
    塊list: Vec<識別子の付いた塊>,
}

impl M不変Data for 頭と塊の列 {}
impl MValueObject for 頭と塊の列 {}

impl 頭と塊の列 {
    /// 頭と、識別子の付いた塊の列から作る。
    pub fn from頭と塊list(頭: Vec<u8>, 塊list: Vec<識別子の付いた塊>) -> Self {
        Self { 頭, 塊list }
    }

    /// 塊の列の意味を書いた、ファイルの種類ごとのバイト列。
    pub fn 頭(&self) -> &[u8] {
        &self.頭
    }

    /// 識別子の付いた塊を並べた順の列。
    pub fn 塊list(&self) -> &[識別子の付いた塊] {
        &self.塊list
    }

    /// 件を1つだけ持つ容れ物のバイト列。明示の保存で書くファイルと同じバイト列である。
    pub fn to容れ物のバイト列(&self, 見出し: &容れ物の見出し) -> Vec<u8> {
        self.to件を1つだけ持つ容れ物(見出し).バイト列list().concat()
    }

    /// 容れ物のバイト列を読み、最後に採った件から容れ物の読み込み結果を作る。中身が壊れている場合や、読み込みに必要なメモリを確保できない場合は失敗を返す。
    pub fn try_parse容れ物のバイト列(バイト列: &[u8], 見出し: &容れ物の見出し) -> Result<容れ物の読み込み結果, 容れ物のreadError> {
        容れ物の読み手::from読み元(メモリの読み元::fromバイト列(バイト列))
            .try_read容れ物(見出し)
            .map_err(読み元の入出力を含む容れ物のreadError::into容れ物のreaderror)
    }

    /// 件を1つだけ持つ容れ物として全部書き直したときのファイルの大きさ。自動保存を詰め直すかの判断に使う、今有効な中身の大きさである。件を組む前の各部分の長さの和で計算する。
    pub fn calc容れ物の大きさ(&self) -> u64 {
        件を1つだけ持つ容れ物::calc大きさ(self)
    }

    // 件を1つだけ持つ容れ物として書くバイト列の列。頭と塊はコピーせずに借りる。
    pub(crate) fn to件を1つだけ持つ容れ物<'列>(&'列 self, 見出し: &容れ物の見出し) -> 件を1つだけ持つ容れ物<'列> {
        件を1つだけ持つ容れ物::from見出しと頭と塊の列(見出し, self)
    }

    // 容れ物のファイルを読み、最後に採った件から容れ物の読み込み結果を作る。外の Result は入出力の失敗、内の Result は中身の問題による失敗か、メモリの確保に失敗した理由を返す。
    pub(crate) fn try_read容れ物のファイル(ファイル: std::fs::File, 見出し: &容れ物の見出し) -> std::io::Result<Result<容れ物の読み込み結果, 容れ物のreadError>> {
        容れ物の読み手::from読み元(ファイルの読み元::try_fromファイル(ファイル)?)
            .try_read容れ物(見出し)
            .map(Ok)
            .or_else(|理由| 理由.try_into容れ物のreaderror().map(Err))
    }
}

// メモリ上のバイト数を、ファイル内の長さと同じ u64 にする。書く側・読む側・大きさの計算での型変換を、この1か所にまとめる。usize は u64 に収まるので、溢れることは起きない。
fn バイト数をu64へ変換する(バイト数: usize) -> u64 {
    u64::try_from(バイト数).unwrap_or(u64::MAX)
}
