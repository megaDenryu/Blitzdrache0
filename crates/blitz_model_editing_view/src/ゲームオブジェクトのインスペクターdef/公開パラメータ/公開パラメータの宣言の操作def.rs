//! 画面で確定した操作から、現在の宣言を読んでコマンドを組む。

#[path = "新しい宣言の計算.rs"]
mod 新しい宣言の計算;

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::開いているファイルの管理;
use blitz_editor_view::ファイルを映すパネルが求める操作;
use blitz_game_catalog::{ゲームの物のtraitの不変の識別子, 目録};
use blitz_prefab_editing_core::{プレハブCommand, 公開パラメータの名前, 公開パラメータの対象, 公開パラメータの許す範囲, 公開パラメータの識別子};

use super::公開パラメータの材料の元def::find開いている参照先;
use super::公開パラメータの範囲の端def::公開パラメータの範囲の端;
use crate::映しているプレハブdef::映しているプレハブ;
use 新しい宣言の計算::try_calc新しい宣言;

#[derive(Debug, Clone, PartialEq)]
pub(in super::super) enum 公開パラメータの宣言の操作 {
    宣言する(公開パラメータの対象),
    宣言を外す(公開パラメータの識別子),
    名前を変える(公開パラメータの識別子, String),
    範囲の端を変える(公開パラメータの識別子, 公開パラメータの範囲の端, String),
    条件を変える(公開パラメータの識別子, Option<ゲームの物のtraitの不変の識別子>),
}

impl M不変Data for 公開パラメータの宣言の操作 {}
impl MValueObject for 公開パラメータの宣言の操作 {}

impl 公開パラメータの宣言の操作 {
    pub(in super::super) fn calc求める操作(
        &self, ファイル: &映しているプレハブ<'_>, 管理: &開いているファイルの管理, 目録: Option<&目録>
    ) -> Option<ファイルを映すパネルが求める操作<プレハブCommand>> {
        let プレハブ = ファイル.プレハブ();
        let 宣言の表 = プレハブ.公開パラメータの宣言の表();
        let 答え = match self {
            Self::宣言する(対象) => {
                if 宣言の表.values().any(|宣言| &宣言.対象 == 対象) {
                    return None;
                }
                try_calc新しい宣言(プレハブ, 目録, 対象, |先| find開いている参照先(管理, 先)).map(プレハブCommand::公開パラメータを宣言する).map(Some)
            }
            Self::宣言を外す(識別子) => Ok(宣言の表.contains_key(識別子).then_some(プレハブCommand::公開パラメータの宣言を外す(*識別子))),
            Self::名前を変える(識別子, 入力) => {
                let 宣言 = 宣言の表.get(識別子)?;
                公開パラメータの名前::try_from文字列(入力)
                    .map(|名前| (名前 != 宣言.名前).then(|| プレハブCommand::公開パラメータの名前と許す範囲を変える(*識別子, 名前, 宣言.許す範囲.clone())))
                    .map_err(|理由| 理由.to_string())
            }
            Self::範囲の端を変える(識別子, 端, 入力) => {
                let 宣言 = 宣言の表.get(識別子)?;
                端.try_calc変更した範囲(&宣言.許す範囲, 入力)
                    .map(|範囲| (範囲 != 宣言.許す範囲).then(|| プレハブCommand::公開パラメータの名前と許す範囲を変える(*識別子, 宣言.名前.clone(), 範囲)))
                    .map_err(str::to_owned)
            }
            Self::条件を変える(識別子, 条件) => {
                let 宣言 = 宣言の表.get(識別子)?;
                let 公開パラメータの許す範囲::プレハブの参照(今の条件) = &宣言.許す範囲 else { return None };
                Ok((条件 != 今の条件).then(|| プレハブCommand::公開パラメータの名前と許す範囲を変える(*識別子, 宣言.名前.clone(), 公開パラメータの許す範囲::プレハブの参照(条件.clone()))))
            }
        };
        match 答え {
            Ok(コマンド) => コマンド.map(|コマンド| ファイル.プレハブのコマンドを当てる操作(コマンド)),
            Err(理由) => Some(ファイルを映すパネルが求める操作::入力の拒否 {
                できなかったこと: "公開パラメータの宣言を変更すること".to_owned(),
                理由,
            }),
        }
    }
}
