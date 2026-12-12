//! 一覧を開いたときに、型とコマンドの確認を候補ごとに求める。

use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{アセットの識別子, ファイルの種類, プロジェクトフォルダーからの相対パス, 編集できるファイル, 開いているファイルの管理};
use blitz_game_catalog::{ゲームの物のtraitの不変の識別子, 目録};
use blitz_prefab_editing_core::{プレハブ, プレハブの型, プレハブの型の材料, プレハブの型の計算, プレハブの種類, 公開パラメータの値の変更, 公開パラメータの値の表};

use super::インスタンスの公開パラメータの宛先def::インスタンスの公開パラメータの宛先;

/// 差し込み口の候補一覧とは、どの公開パラメータの候補を開いているか、その条件と、開いた時点の候補の列のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in super::super) struct 差し込み口の候補一覧 {
    宛先: インスタンスの公開パラメータの宛先,
    条件: Option<ゲームの物のtraitの不変の識別子>,
    候補list: Arc<[差し込み口の候補]>,
}

impl M不変Data for 差し込み口の候補一覧 {}
impl MValueObject for 差し込み口の候補一覧 {}

/// 差し込み口の候補とは、候補のアセットの識別子と相対パスと、コマンドの確認で断られた理由の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct 差し込み口の候補 {
    pub(super) 識別子: アセットの識別子,
    pub(super) 相対パス: プロジェクトフォルダーからの相対パス,
    pub(super) 選べない理由: Option<String>,
}

impl M不変Data for 差し込み口の候補 {}
impl MValueObject for 差し込み口の候補 {}

impl 差し込み口の候補一覧 {
    pub(super) fn from宛先と条件と開いているファイル(
        宛先: インスタンスの公開パラメータの宛先, 条件: Option<ゲームの物のtraitの不変の識別子>, プレハブ: &プレハブ, 管理: &開いているファイルの管理, 目録: Option<&目録>
    ) -> Self {
        let 参照の表 = Arc::new(管理.calcアセットの参照の表());
        let 要約の表 = 条件.is_some().then(|| 管理.calcアセットの要約の表());
        let mut 型の計算 = プレハブの型の計算::new(|先| 要約の表.as_ref()?.find要約(先)?.as中身::<プレハブの型の材料>());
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
                let コマンド = 宛先.calc値を変えるコマンド(公開パラメータの値の変更::プレハブの参照(項目.識別子(), Arc::clone(&参照の表)));
                差し込み口の候補 {
                    識別子: 項目.識別子(),
                    相対パス: 項目.相対パス().clone(),
                    選べない理由: プレハブ.checkコマンド(&コマンド).err().map(|理由| 理由.to_string()),
                }
            })
            .collect();
        Self { 宛先, 条件, 候補list }
    }

    pub(in super::super) fn 宛先(&self) -> インスタンスの公開パラメータの宛先 {
        self.宛先
    }

    pub(super) fn 条件(&self) -> &Option<ゲームの物のtraitの不変の識別子> {
        &self.条件
    }

    pub(super) fn 候補list(&self) -> &[差し込み口の候補] {
        &self.候補list
    }
}
