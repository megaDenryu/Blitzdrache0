//! 採取1回の起動条件を、由来ファイルの1行として書き、判定の側が同じ文字列で読み戻す工程。
//! 受け取るのは採取条件または由来ファイルの置き場と名前、返すのは旗の行または読み戻した旗である。
//!
//! 書く側と読む側で文字列を1つのモジュールへ閉じるのは、判定が「後処理なしの対」のつもりで後処理ありの絵を
//! 突き合わせても、文字列がずれていれば誰も気づかないためである。旗の記録が無ければ、判定は自分がどの構成の絵を
//! 見ているかを絵からは知りようがない。
//!
//! `影可視度を可視化したか`・`明示境界を切ったか`・`影のキャスターを切ったか`が`None`の由来は、その欄を足す前に
//! 採った古い採取である。欄の有無で失敗させるのは、その欄を実際に要る段(影の検査点)だけにする。遠景の検査点は
//! 影可視度を読まないため、古い採取のままでも判定を続けられる。無いことを`false`へ丸めると、診断の絵を本番の絵
//! として突き合わせうる。

mod flag_line;
mod on_off;

use flag_line::採取の旗の行;
use on_off::入切;

use crate::verify::遠景の検収のパス;

use super::super::plan::採取条件;
use crate::distant_view::error::採取の読み取りError;

const 旗の行の前置き: &str = "capture-flags ";

/// 採取の起動条件のうち、判定が絵の突き合わせ方を決めるために読み戻すもの。
#[derive(Debug, PartialEq, Eq)]
pub(in crate::distant_view) struct 採取の旗 {
    局所可視性を使うか: bool,
    遠景の影を使うか: bool,
    後処理を使うか: bool,
    影可視度を可視化したか: Option<bool>,   // 影可視度の可視化の記録
    明示境界を切ったか: Option<bool>,       // 距離区分の再配分を切って走ったかの記録
    影のキャスターを切ったか: Option<bool>, // 影のキャスターを1つも積まずに走ったかの記録
}

impl 採取の旗 {
    pub(in crate::distant_view) fn from採取条件(条件: &採取条件) -> Self {
        Self {
            局所可視性を使うか: !条件.局所可視性を使わない,
            遠景の影を使うか: !条件.遠景影を使わない,
            後処理を使うか: !条件.後処理を使わない,
            影可視度を可視化したか: Some(条件.影可視度を可視化する),
            明示境界を切ったか: Some(条件.明示境界を使わない),
            影のキャスターを切ったか: Some(条件.影のキャスターを使わない),
        }
    }

    pub(in crate::distant_view) fn 後処理を使うか(&self) -> bool {
        self.後処理を使うか
    }

    /// 影可視度の可視化の記録。欄を持たない古い採取では`None`であり、読む側が採り直しを促す。
    pub(in crate::distant_view) fn 影可視度を可視化したか(&self) -> Option<bool> {
        self.影可視度を可視化したか
    }

    /// 距離区分の再配分を切って走ったかの記録。欄を持たない古い採取では`None`である。
    pub(in crate::distant_view) fn 明示境界を切ったか(&self) -> Option<bool> {
        self.明示境界を切ったか
    }

    /// 影のキャスターを切って走ったかの記録。欄を持たない古い採取では`None`である。
    pub(in crate::distant_view) fn 影のキャスターを切ったか(&self) -> Option<bool> {
        self.影のキャスターを切ったか
    }

    /// 局所可視性(SSAO)を使って走ったかの記録。散布の主判定が、幾何だけが変わる対であることを確かめる。
    pub(in crate::distant_view) fn 局所可視性を使うか(&self) -> bool {
        self.局所可視性を使うか
    }

    pub(super) fn to行(&self) -> String {
        format!(
            "{旗の行の前置き}ssao={} distant-shadow={} post={} shadow-visibility={} no-explicit-bands={} no-shadow-casters={}",
            入切(self.局所可視性を使うか),
            入切(self.遠景の影を使うか),
            入切(self.後処理を使うか),
            self.影可視度を可視化したか.map_or("unrecorded", 入切),
            self.明示境界を切ったか.map_or("unrecorded", 入切),
            self.影のキャスターを切ったか.map_or("unrecorded", 入切)
        )
    }

    /// 名前の由来ファイルから旗の行を1本読む。行が無いのは古い採取であり、判定が
    /// 条件を確かめられないまま通ることを防ぐため、読めない文字列と同じく採取の読み取りの破れにする。
    pub(in crate::distant_view) fn try_由来ファイルから読む(置き場: &遠景の検収のパス, 名前: &str) -> Result<Self, 採取の読み取りError> {
        let 行 = 採取の旗の行::try_由来ファイルから読み出す(置き場, 名前)?;
        Ok(Self {
            局所可視性を使うか: 行.try_入切を読む("ssao=")?,
            遠景の影を使うか: 行.try_入切を読む("distant-shadow=")?,
            後処理を使うか: 行.try_入切を読む("post=")?,
            影可視度を可視化したか: 行.try_記録があれば入切を読む("shadow-visibility=")?,
            明示境界を切ったか: 行.try_記録があれば入切を読む("no-explicit-bands=")?,
            影のキャスターを切ったか: 行.try_記録があれば入切を読む("no-shadow-casters=")?,
        })
    }
}
