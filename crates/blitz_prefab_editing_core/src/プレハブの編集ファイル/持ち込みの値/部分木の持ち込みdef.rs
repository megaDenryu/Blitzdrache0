//! @explain @see 部分木の持ち込み: 外で作った部分木を、形・材質・画像と一緒に1回で足す、プレハブCommandの値。
//! 持ち込む先・ノードの列(先行順)・新しい形の列・足す画像の列・足す材質の列を持つ。ノードの列の最初が部分木の根であり、根の親は持ち込む先の親、ほかのノードの親は列の中の前にあるノードである。子の順は列の順である。
//! 確認の決まりは `持ち込む部分木と木の編集先` が持つ。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断6。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::履歴の項目の大きさ;
use blitz_model_editing_core::{モデルの材質Command, モデルの画像Command, モデル全体の値Command};

use super::{持ち込むノード, 持ち込む先, 持ち込む材質, 持ち込む画像};
use crate::新しい形;

/// @explain 部分木の持ち込みとは、外で作った部分木を足すコマンドの値のことである。持ち込む先・ノードの列・新しい形の列・足す画像の列・足す材質の列の組であり、どの識別子も値として持つ。
#[derive(Debug, Clone, PartialEq)]
pub struct 部分木の持ち込み {
    持ち込む先: 持ち込む先,
    ノードlist: Vec<持ち込むノード>,
    新しい形list: Vec<新しい形>,
    画像list: Vec<持ち込む画像>,
    材質list: Vec<持ち込む材質>,
}

impl M不変Data for 部分木の持ち込み {}
impl MValueObject for 部分木の持ち込み {}

impl 部分木の持ち込み {
    /// @explain 持ち込む先・ノードの列・新しい形の列・足す画像の列・足す材質の列から作る。決まりは確認が見る。
    pub fn from持ち込む先とノードlistと新しい形listと画像listと材質list(
        持ち込む先: 持ち込む先, ノードlist: Vec<持ち込むノード>, 新しい形list: Vec<新しい形>, 画像list: Vec<持ち込む画像>, 材質list: Vec<持ち込む材質>
    ) -> Self {
        Self {
            持ち込む先,
            ノードlist,
            新しい形list,
            画像list,
            材質list,
        }
    }

    pub fn 持ち込む先(&self) -> 持ち込む先 {
        self.持ち込む先
    }

    /// @explain 先行順のノードの列。
    pub fn ノードlist(&self) -> &[持ち込むノード] {
        &self.ノードlist
    }

    /// @explain 形Mapへ入れる新しい形の列。
    pub fn 新しい形list(&self) -> &[新しい形] {
        &self.新しい形list
    }

    /// @explain 名前付きの画像Mapへ足す画像を、足す順に並べた列。
    pub fn 画像list(&self) -> &[持ち込む画像] {
        &self.画像list
    }

    /// @explain 材質Mapへ足す材質を、足す順に並べた列。
    pub fn 材質list(&self) -> &[持ち込む材質] {
        &self.材質list
    }

    // @explain 足す画像を足す順に、続けて足す材質を足す順に、ファイル全体の値のコマンドへ変えた列。確認が、1つずつ前の書き換えを当てた仮のファイル全体の値の上で通す。
    pub(crate) fn toモデル全体の値のコマンドlist(&self) -> Vec<モデル全体の値Command> {
        let 画像のコマンド = self.画像list.iter().map(|画像| {
            モデル全体の値Command::画像(モデルの画像Command::画像を足す {
                画像: 画像.識別子(),
                名前: 画像.名前().clone(),
                中身: 画像.中身().clone(),
            })
        });
        let 材質のコマンド = self.材質list.iter().map(|材質| {
            モデル全体の値Command::材質(モデルの材質Command::材質を足す {
                材質: 材質.識別子(), 値: 材質.値().clone()
            })
        });
        画像のコマンド.chain(材質のコマンド).collect()
    }

    // @explain @contract このコマンドの履歴の項目の大きさ。足す画像の画素のバイト数の和であり、今の「画像を足す」と同じ数え方である。
    pub(crate) fn calc履歴の項目の大きさ(&self) -> 履歴の項目の大きさ {
        let バイト数: usize = self.画像list.iter().map(|画像| 画像.中身().寸法().calc画素のバイト数()).sum();
        履歴の項目の大きさ::fromバイト数(u64::try_from(バイト数).unwrap_or(u64::MAX))
    }
}
