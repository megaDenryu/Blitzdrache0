//! 一覧を読んだ結果は、一覧の読み込みと選んでいた名前の照合を一緒に行った成果を持つ。

use super::再生の選択肢の一覧の状態;
use crate::再生の層def::一覧を読み直した結果Result;
use crate::再生の層の実装def::ゲーム置き場def::ゲーム置き場;
use blitz_editor_core::ルートの生成Error;
use blitz_world_execution::ホストが使う名前::再生の選択肢の名前;

// 一覧を読んだ結果とは、読み込んだ一覧の状態と、選んでいた名前を照合した結果の組のことである。読み込みの直後に使い切るため、設計解釈マーカーを付けない。
pub(in crate::再生の層の実装def) struct 一覧を読んだ結果 {
    一覧: 再生の選択肢の一覧の状態,
    結果: 一覧を読み直した結果Result,
}

impl 一覧を読んだ結果 {
    pub(in crate::再生の層の実装def) fn from置き場と覚えていた名前(置き場: Result<&ゲーム置き場, &ルートの生成Error>, 名前: Option<再生の選択肢の名前>) -> Self {
        let 一覧 = 一覧を読む(置き場, 名前.as_ref());
        let 結果 = 一覧.選んでいた名前を確かめた結果(名前);
        Self { 一覧, 結果 }
    }
    pub(in crate::再生の層の実装def) fn 結果(&self) -> &一覧を読み直した結果Result {
        &self.結果
    }
    pub(in crate::再生の層の実装def) fn into一覧(self) -> 再生の選択肢の一覧の状態 {
        self.一覧
    }
}

// 一覧の読み込みは、DLL と覚えていた名前を照合する工程であり、読み直す持ち主から切り離して結果と一緒に構築する。
fn 一覧を読む(置き場: Result<&ゲーム置き場, &ルートの生成Error>, 選んでいた名前: Option<&再生の選択肢の名前>) -> 再生の選択肢の一覧の状態 {
    let 置き場 = match 置き場 {
        Ok(置き場) => 置き場,
        Err(誤り) => return 再生の選択肢の一覧の状態::読めない理由から(format!("動いているエディターの場所を読めない: {誤り}"), None),
    };
    let 記録の識別 = 置き場.try_ビルドの記録の識別().ok();
    let ゲームのdll = match 置き場.try_ゲームのdllを読み込む() {
        Ok(ゲームのdll) => ゲームのdll,
        Err(誤り) => return 再生の選択肢の一覧の状態::読めない理由から(誤り.to_string(), 記録の識別),
    };
    let 一覧 = ゲームのdll.再生の選択肢list().clone();
    let 記録の識別 = ゲームのdll.ビルドの記録の識別().clone();
    if let Err(誤り) = ゲームのdll.try_外す() {
        log::error!("[blitz_editor] 再生の選択肢の一覧を読んだ後に、ゲームのDLLを外せなかった: {誤り}");
    }
    let 選んでいる位置 = 選んでいた名前.and_then(|名前| 一覧.項目list().iter().position(|項目| 項目.名前() == 名前)).unwrap_or(0);
    再生の選択肢の一覧の状態::読めた {
        一覧, 選んでいる位置, 記録の識別
    }
}
