// @explain @contract 持ち込みの形の確認: 部分木を持ち込むコマンドが足す新しい形の確認。受け取るのは画像と材質を足した後の仮のファイル全体の値であり、返すのは断る理由だけである。
// 新しい形は、識別子が発行できて重ならず、形の材質の層などがファイル全体の値に合い、持ち込むノードのどれかから指されなければならない。ノードは、新しい形の列に無い形を指せない。
// 識別子は、小さい順に見て、前の識別子まで割り当てた後の次に発行する識別子以下で、形Mapで使われていないものだけを認める。次に発行する識別子から連番の列も、使われていない古い番号を混ぜた列も通る。

use std::collections::{BTreeMap, BTreeSet};

use blitz_model_editing_core::{モデル全体の値, 形の識別子};

use super::持ち込む部分木と木の編集先;
use crate::{プレハブのコマンドの確認Error, 新しい形, 木のコマンドの確認Error, 部分木の持ち込み, 部分木の持ち込みの確認Error};

impl 持ち込む部分木と木の編集先<'_> {
    pub(super) fn check新しい形(&self, 足した後の全体の値: &モデル全体の値) -> Result<(), プレハブのコマンドの確認Error> {
        let 新しい形set = check新しい形が重ならない(self.持ち込み.新しい形list())?;
        self.check形の識別子を発行できる(&新しい形set)?;
        for 新しい形 in self.持ち込み.新しい形list() {
            足した後の全体の値
                .check形をまたぐ不変条件(&BTreeMap::from([(新しい形.識別子(), 新しい形.形().形())]))
                .map_err(|理由| 木のコマンドの確認Error::新しい形がファイル全体の値と合わない { 形: 新しい形.識別子(), 理由 })?;
        }
        check新しい形が指されている(self.持ち込み, &新しい形set)?;
        Ok(())
    }

    // @explain 識別子を小さい順に見て、次に発行する形の識別子以下であり、形Mapで使われていないことを確認する。
    fn check形の識別子を発行できる(&self, 新しい形set: &BTreeSet<形の識別子>) -> Result<(), 木のコマンドの確認Error> {
        let 形map = self.編集先.形map;
        let 次に発行する形 = 形map.次に発行する識別子();
        let mut 次 = 次に発行する形;
        for 形 in 新しい形set {
            if *形 > 次 || 形map.find(*形).is_some() {
                return Err(木のコマンドの確認Error::形の識別子を発行できない { 形: *形, 次に発行する形 });
            }
            let 形の次の番号 = 形.番号().checked_add(1).ok_or(木のコマンドの確認Error::識別子を使い切った)?;
            次 = 次.max(形の識別子::from番号(形の次の番号));
        }
        Ok(())
    }
}

// @explain @contract 新しい形の識別子を重複なく集めたSet。重複があれば断る。
fn check新しい形が重ならない(新しい形list: &[新しい形]) -> Result<BTreeSet<形の識別子>, 部分木の持ち込みの確認Error> {
    let mut 新しい形set = BTreeSet::new();
    for 新しい形 in 新しい形list {
        if !新しい形set.insert(新しい形.識別子()) {
            return Err(部分木の持ち込みの確認Error::形の識別子が重なる { 形: 新しい形.識別子() });
        }
    }
    Ok(新しい形set)
}

// @explain ノードが指す形がどれも新しい形の列にあり、新しい形がどれもノードのどれかから指されていることを確認する。
fn check新しい形が指されている(持ち込み: &部分木の持ち込み, 新しい形set: &BTreeSet<形の識別子>) -> Result<(), 部分木の持ち込みの確認Error> {
    let mut 指された形set = BTreeSet::new();
    for ノード in 持ち込み.ノードlist() {
        for 形 in ノード.中身().iter指す形() {
            if !新しい形set.contains(&形) {
                return Err(部分木の持ち込みの確認Error::新しい形の列に無い形を指している {
                    ゲームオブジェクト: ノード.識別子(), 形
                });
            }
            指された形set.insert(形);
        }
    }
    match 新しい形set.difference(&指された形set).next() {
        Some(形) => Err(部分木の持ち込みの確認Error::新しい形が指されていない { 形: *形 }),
        None => Ok(()),
    }
}
