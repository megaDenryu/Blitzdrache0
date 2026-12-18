//! @explain 再生の選択肢Listを読んだ結果は、一覧の読み込みと選んでいた名前の照合を一緒に行った成果を持つ。

use super::再生の選択肢Listの状態;
use crate::再生の層def::再生の選択肢Listの読み直しResult;
use crate::再生の層の実装def::ゲームの場所def::ゲームの場所;
use blitz_editor_core::ルートの生成Error;
use blitz_world_execution::ホストが使う名前::再生の選択肢の名前;

// @explain @purpose 再生の選択肢Listを読んだ結果とは、読み込んだ一覧の状態と、選んでいた名前を照合した結果の組のことである。読み込みの直後に使い切るため、設計解釈マーカーを付けない。
pub(in crate::再生の層の実装def) struct 再生の選択肢Listを読んだ結果 {
    一覧: 再生の選択肢Listの状態,
    結果: 再生の選択肢Listの読み直しResult,
}

impl 再生の選択肢Listを読んだ結果 {
    pub(in crate::再生の層の実装def) fn from場所と覚えていた名前(場所: Result<&ゲームの場所, &ルートの生成Error>, 名前: Option<再生の選択肢の名前>) -> Self {
        let 一覧 = 再生の選択肢Listの状態::read再生の選択肢list(場所, 名前.as_ref());
        let 結果 = 一覧.選んでいた名前で読み直しの結果を判定する(名前);
        Self { 一覧, 結果 }
    }
    pub(in crate::再生の層の実装def) fn 結果(&self) -> &再生の選択肢Listの読み直しResult {
        &self.結果
    }
    pub(in crate::再生の層の実装def) fn into再生の選択肢listの状態(self) -> 再生の選択肢Listの状態 {
        self.一覧
    }
}
