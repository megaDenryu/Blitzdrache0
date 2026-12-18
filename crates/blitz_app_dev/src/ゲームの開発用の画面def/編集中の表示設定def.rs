//! @explain @purpose スライダーが動かす、露出とブレンドの編集中の値。本体の表示設定をコピーして作り、スライダーが直接書き換え、編集結果を操作のlistにして本体へ返す。
//! eguiが`&mut f32`しか受け付けずスライダーが直接動かすため、書き換えのための参照を貸す。1回の描画機会の中だけ持つ。

use blitz_app::{表示設定, 表示設定の操作};
use blitz_appearance::露出倍率;
use blitz_running_world::アニメーションのブレンド係数;

pub(super) struct 編集中の表示設定 {
    露出: 露出倍率,
    ブレンド: アニメーションのブレンド係数,
}

impl 編集中の表示設定 {
    pub(super) fn from表示設定(表示設定: 表示設定) -> Self {
        Self {
            露出: 表示設定.露出(),
            ブレンド: 表示設定.ブレンド(),
        }
    }

    pub(super) fn 露出mut(&mut self) -> &mut 露出倍率 {
        &mut self.露出
    }

    pub(super) fn ブレンドmut(&mut self) -> &mut アニメーションのブレンド係数 {
        &mut self.ブレンド
    }

    // @explain 露出とブレンドの両方を、編集中の値で書き換える操作にする。
    pub(super) fn to表示設定の操作list(&self) -> Vec<表示設定の操作> {
        vec![表示設定の操作::露出を書き換える(self.露出), 表示設定の操作::ブレンドを書き換える(self.ブレンド)]
    }
}
