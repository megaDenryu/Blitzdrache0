//! フレームの組み立ての方式が持つ時間再構成方式を、レンダラーの生成へ渡す時間再構成の描画設定へ写す工程。
//! 受け取るのはフレームの組み立ての方式、返すのはGPU境界の型の時間再構成の描画設定である。
//!
//! ここに置くのは、ゲームとエディターが同じ変換を通ってレンダラーを組むためである。変換が`blitz_app`にあると、
//! エディターは`blitz_app`を知らないため同じ変換を自前で書くことになり、2つの変換が食い違えば絵がずれる。
//! 混合の2つの数はCPU正本の既定値をそのまま開く。描画側に値の写しを置かないことが、
//! slangの写しとの一致検査を`crates/blitz_engine/src/temporal_reconstruction/constants.rs`1つへ向けさせる。
//! 参照: `_doc/設計/時間再構成.md`「判断d」、`_doc/設計/ネイティブ版エディター基盤.md`「判断13」

use blitz_engine::temporal_reconstruction::{今のフレームの寄与率, 出現領域の相対許容, 時間再構成方式};
use blitz_render::temporal_reconstruction::時間再構成の描画設定;

use super::フレームの組み立ての方式;

impl フレームの組み立ての方式 {
    /// レンダラーの生成へ渡す時間再構成の描画設定。方式をGPU境界の型へ写し、混合の2つの数はCPU正本の既定値を開く。
    pub fn to時間再構成の描画設定(&self) -> 時間再構成の描画設定 {
        時間再構成の描画設定 {
            方式: match self.時間再構成方式() {
                時間再構成方式::使わない => blitz_render::temporal_reconstruction::時間再構成方式::使わない,
                時間再構成方式::履歴混合 => blitz_render::temporal_reconstruction::時間再構成方式::履歴混合,
            },
            今のフレームの寄与率: 今のフレームの寄与率::default().値(),
            出現領域の相対許容: 出現領域の相対許容::default().値(),
        }
    }
}
