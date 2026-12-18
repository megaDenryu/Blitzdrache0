//! @purpose @contract ゲームの具体の型を知らない読み込み器と、ゲームのDLLを結ぶ契約。

use crate::ホストが使う名前::{ゲーム操作の適用の方式, 世界実行の入口, 動く個体の描画先};
use crate::再生の選択肢list::再生の選択肢List;
use crate::再生の選択肢の名前def::再生の選択肢の名前;
use crate::再生の選択肢の検索error::再生の選択肢の検索Error;

/// @purpose 選択肢と世界実行の構築を公開する、dynで呼べるゲームのDLLの入口。
pub trait ゲームのDLLの入口 {
    /// @explain DLLの中を指さない、所有する名前と説明の一覧を答える。
    fn 再生の選択肢list(&self) -> 再生の選択肢List;

    /// @explain 選んだ名前をゲーム固有の選択肢へ写して世界実行を作る。未知の名前は拒む。
    fn try_世界実行を作る(
        &self, 選択肢: &再生の選択肢の名前, 操作の適用の方式: ゲーム操作の適用の方式, プレイヤーの描画先: 動く個体の描画先
    ) -> Result<Box<dyn 世界実行の入口>, 再生の選択肢の検索Error>;
}

/// @coupled 同じコンパイラとフラグで組んだゲームのDLLから探す、引数なしのRustの関数の型。
pub type ゲームのDLLの入口の関数 = fn() -> Box<dyn ゲームのDLLの入口>;

/// @external libloadingのLibrary::getへ渡すASCIIの公開名。末尾のNULを含む。
pub const ゲームのDLLの入口の公開名: &[u8] = b"blitz_game_dll_entry\0";
