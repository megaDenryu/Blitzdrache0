//! @explain @contract 世界実行を作ったゲームは、世界を起動する前だけ、世界実行と DLL と出どころの持ち主を一緒に持つ。

use super::super::遊ぶ世界def::遊ぶ世界;
use super::作りかけのゲームdef::作りかけのゲーム;
use super::動かしているゲームdef::動かしているゲーム;
use crate::再生の層def::遊ぶ世界の生成Error;
use blitz_render::レンダラー;
use blitz_running_world::再生の構成値;
use blitz_world_execution::ホストが使う名前::世界実行の入口;

// @proof @purpose 世界実行を作ったゲームとは、作った世界実行と、その DLL と出どころを保持する作りかけのゲームの組のことである。起動の途中だけに在るため、設計解釈マーカーを付けない。
pub(super) struct 世界実行を作ったゲーム {
    世界実行: Box<dyn 世界実行の入口>,
    作りかけ: 作りかけのゲーム,
}

impl 世界実行を作ったゲーム {
    pub(super) fn from世界実行と作りかけ(世界実行: Box<dyn 世界実行の入口>, 作りかけ: 作りかけのゲーム) -> Self {
        Self { 世界実行, 作りかけ }
    }
    pub(super) fn try_起動する(self, 世界: 遊ぶ世界, 構成値: 再生の構成値, レンダラー: &mut レンダラー) -> Result<動かしているゲーム, 遊ぶ世界の生成Error> {
        let 材料 = 世界.into起動材料(構成値.into動いている世界の部品(self.世界実行));
        self.作りかけ.try_起動する(材料, レンダラー)
    }
}
