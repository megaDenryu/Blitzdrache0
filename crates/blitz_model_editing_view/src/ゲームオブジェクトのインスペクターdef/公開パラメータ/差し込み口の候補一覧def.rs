//! 一覧を開いたときに、型とコマンドの確認を候補ごとに求め、開いた時点の候補とコマンドの確認結果をモーダルに並べる。

use blitz_editor_view::お知らせの文;
use blitz_editor_view::{ファイルを映すパネルの操作, 小さく淡い文字, 画面の文};
use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{ファイルの種類, 開いているファイルの管理, 開いている編集ファイルの識別子};
use blitz_game_catalog::{ゲームの物のtraitの不変の識別子, 目録};
use blitz_prefab_editing_core::{プレハブの型, プレハブの型の材料, プレハブの型の計算, プレハブの種類, 公開パラメータの値の変更, 公開パラメータの値の表};
use sengen_egui::{ノード, ボタン, モーダル, 文字表示, 画素, 縦積み};

use super::インスタンスの公開パラメータの対象def::インスタンスの公開パラメータの対象;
use super::公開パラメータの値の操作def::公開パラメータの値の操作;
use super::差し込み口の候補def::差し込み口の候補;
use super::差し込み口の候補list::差し込み口の候補List;
use crate::映している木を持つ編集ファイルdef::映している木を持つ編集ファイル;
use crate::木の一覧に映す種類def::木の一覧に映す種類;

/// 差し込み口の候補一覧とは、どの公開パラメータの候補を開いているか、その条件と、開いた時点の候補の列のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in super::super) struct 差し込み口の候補一覧 {
    対象: インスタンスの公開パラメータの対象,
    条件: Option<ゲームの物のtraitの不変の識別子>,
    候補list: Arc<差し込み口の候補List>,
}

impl M不変Data for 差し込み口の候補一覧 {}
impl MValueObject for 差し込み口の候補一覧 {}

impl 差し込み口の候補一覧 {
    pub(super) fn from対象と条件と映しているファイルと管理<種類: 木の一覧に映す種類>(
        対象: インスタンスの公開パラメータの対象,
        条件: Option<ゲームの物のtraitの不変の識別子>,
        ファイル: &映している木を持つ編集ファイル<'_, 種類>,
        管理: &開いているファイルの管理,
        目録: Option<&目録>,
    ) -> Self {
        let 参照の表 = Arc::new(管理.calcアセットの参照の表());
        let 要約の表 = 条件.is_some().then(|| 管理.calcアセットの要約の表());
        let mut 型の計算 = プレハブの型の計算::new(|先| プレハブの型の材料::from要約(要約の表.as_ref()?.find要約(先)?));
        let 入ってくる値 = 公開パラメータの値の表::default();
        let 候補list = 管理
            .アセットの識別子の表()
            .iter種類の項目(&プレハブの種類.種類の名前())
            .filter(|項目| {
                条件.as_ref().is_none_or(|条件| {
                    matches!(型の計算.calc型(項目.識別子(), &入ってくる値),
                        プレハブの型::型を持つ(型) if 目録.is_some_and(|目録| 目録.型がtraitを実装するか(&型, 条件)))
                })
            })
            .map(|項目| {
                let 求め = 対象.calc値を変える求め(公開パラメータの値の変更::プレハブの参照(項目.識別子(), Arc::clone(&参照の表)));
                let 選べない理由 = ファイル.find求めを適用できない理由(&求め);
                差し込み口の候補::from識別子と相対パスと選べない理由(項目.識別子(), 項目.相対パス().clone(), 選べない理由)
            })
            .collect();
        Self {
            対象,
            条件,
            候補list: Arc::new(差し込み口の候補List::from候補list(候補list)),
        }
    }

    pub(in super::super) fn 対象(&self) -> インスタンスの公開パラメータの対象 {
        self.対象
    }

    pub(super) fn 条件(&self) -> &Option<ゲームの物のtraitの不変の識別子> {
        &self.条件
    }

    pub(super) fn 候補list(&self) -> &[差し込み口の候補] {
        self.候補list.候補list()
    }

    pub(in super::super) fn 木を組む(&self, ファイル: 開いている編集ファイルの識別子) -> ノード<ファイルを映すパネルの操作> {
        let 閉じる = 公開パラメータの値の操作::候補一覧を閉じる.intoパネルの操作(ファイル);
        let mut 中身: Vec<ノード<ファイルを映すパネルの操作>> = vec![文字表示("差し込み口に入れるプレハブを選ぶ").into()];
        if self.候補list().is_empty() {
            中身.push(文字表示("条件に合うプレハブがありません。").into());
        }
        中身.extend(self.候補list().iter().map(|候補| {
            let 選ぶ = 公開パラメータの値の操作::候補を選ぶ(self.対象(), 候補.識別子()).intoパネルの操作(ファイル);
            let 候補ボタン = ボタン(候補.相対パス().to斜線で区切った表記(), 選ぶ).有効(候補.選べない理由().is_none());
            let 理由 = 候補.選べない理由().map(|理由| {
                文字表示(お知らせの文::from起きたことと理由(画面の文::from定数("このプレハブは選べません。"), 理由).画面の1行().as表示する文字().to_owned())
                    .装飾(小さく淡い文字)
                    .into()
            });
            ノード::from(縦積み(std::iter::once(候補ボタン.into()).chain(理由).collect()))
        }));
        中身.push(ボタン("閉じる", 閉じる.clone()).into());
        モーダル("インスペクターの差し込み口の候補一覧", true, 中身).閉じたら(閉じる).画面に収める(画素(16.0)).into()
    }
}
