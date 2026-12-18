//! @explain @contract 共有の入口の契約をゲームの具体の列挙へつなぐ。入口自身は状態を持たず、初期化も行わない。

use blitz_engine_shared::blitz_world_execution::ホストが使う名前::{
    ゲームのDLLの入口, ゲーム操作の適用の方式, 世界実行の入口, 再生の選択肢List, 再生の選択肢の名前, 再生の選択肢の検索Error, 動く個体の描画先
};
use blitz_game_rules::再生の選択肢;

pub(crate) struct 再生の入口;

impl ゲームのDLLの入口 for 再生の入口 {
    fn 再生の選択肢list(&self) -> 再生の選択肢List {
        再生の選択肢::calc再生の選択肢list()
    }

    fn try_世界実行を作る(
        &self, 選択肢: &再生の選択肢の名前, 操作の適用の方式: ゲーム操作の適用の方式, プレイヤーの描画先: 動く個体の描画先
    ) -> Result<Box<dyn 世界実行の入口>, 再生の選択肢の検索Error> {
        Ok(再生の選択肢::try_from再生の選択肢の名前(選択肢)?.into世界実行(操作の適用の方式, プレイヤーの描画先))
    }
}
