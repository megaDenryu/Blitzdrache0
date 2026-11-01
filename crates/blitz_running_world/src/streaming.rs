//! チャンクストリーミングの配線。ストリーミングの構成値とチャンク目録から調停を組み立て、毎フレーム、カメラが確定した後のプレイヤー位置を渡して進める。
//! 判断も計算もエンジン側の`ストリーミング調停`が持ち、ここは組み立てと呼び出しだけを扱う。進行の報告は出さず、進行を値で返す。
//! 毎フレームの進行と、そのうちゲームが見る世界の形を変える命令は`advance`にある。
//! `実破棄受け皿`は毎フレーム使い回し、破棄バッチごとのヒープ再確保を避ける。
//! `差し替え前の実破棄待ち束`は、世界差し替えで旧台帳を消した後に届く実破棄を新世界の台帳へ報告しないために持つ。
//! チャンクの束は、動いている世界の描画束の出どころを名指して借りたレンダラー(`出どころを名指したレンダラー`)で足して外し、実破棄もそこから引き取る。出どころごとに引き取るため、前の再生の束の実破棄はこの配線へ届かない。出どころIDは動いている世界だけが持ち、この配線は持たない。

#[path = "streaming/advance.rs"]
mod advance;
#[path = "streaming/build.rs"]
mod build;
#[path = "streaming/bundle_sync.rs"]
mod bundle_sync;
#[path = "streaming/measurement.rs"]
mod measurement;
#[path = "streaming/presence.rs"]
mod presence;
#[path = "streaming/route.rs"]
mod route;
#[path = "streaming/ストリーミングの構成値def.rs"]
mod ストリーミングの構成値def;
#[path = "streaming/チャンク目録の差し替え.rs"]
mod チャンク目録の差し替え;
#[path = "streaming/中心の既定の取り方def.rs"]
mod 中心の既定の取り方def;
#[path = "streaming/地形詳細段の上書き.rs"]
mod 地形詳細段の上書き;
#[path = "streaming/地形詳細段の同期.rs"]
mod 地形詳細段の同期;
#[cfg(test)]
#[path = "streaming/経路tests.rs"]
mod 経路tests;
#[path = "streaming/統合経路.rs"]
mod 統合経路;
#[path = "streaming/起動材料def.rs"]
mod 起動材料def;
#[path = "streaming/載せたチャンクの地面の箱def.rs"]
mod 載せたチャンクの地面の箱def;

pub use advance::ストリーミング進行の材料;
use blitz_engine::{ストリーミングメモリ量, ストリーミング調停, チャンク一辺};
pub(super) use build::try_ストリーミング配線を構築する;
pub use measurement::ストリーミング要約;
pub(super) use presence::ストリーミングの有無;
pub use ストリーミングの構成値def::ストリーミングの構成値;
pub use 中心の既定の取り方def::ストリーミングの中心の既定の取り方Kind;
pub use 起動材料def::ストリーミングの起動材料;

pub(super) struct ストリーミング配線 {
    調停: ストリーミング調停,
    チャンク一辺: チャンク一辺,
    位置決定: route::プレイヤー位置決定,
    計測: measurement::ストリーミング計測,
    上限: ストリーミングメモリ量,
    描画除外座標: Option<blitz_engine::チャンク座標>,
    実破棄受け皿: Vec<blitz_render::描画束ID>,             // 実破棄済み束IDの受け皿
    差し替え前の実破棄待ち束: Vec<blitz_render::描画束ID>, // 世界差し替えをまたぐ実破棄の識別一覧
    地形lod: 地形詳細段の同期::地形LOD配線,
    地面の箱: 載せたチャンクの地面の箱def::載せたチャンクの地面の箱,
}

impl ストリーミング配線 {
    pub(super) fn calc載せたチャンクの地面を囲む箱(&self) -> Option<blitz_engine::世界の境界箱> {
        self.地面の箱.calc地面を囲む箱()
    }

    pub(super) fn 一辺(&self) -> チャンク一辺 {
        self.チャンク一辺
    }

    /// 世界の形を尋ねる口が読込済みチャンクの形状の候補の選別を組むために借りる。
    pub(super) fn 調停(&self) -> &ストリーミング調停 {
        &self.調停
    }

    pub(super) fn try_チャンク目録の一辺を検査する(&self, 新しい目録: &blitz_engine::チャンク目録) -> Result<(), blitz_engine::チャンク目録の差し替えError> {
        let 新一辺 = 新しい目録.一辺();
        if self.チャンク一辺 == 新一辺 {
            return Ok(());
        }
        Err(blitz_engine::チャンク目録の差し替えError::チャンク一辺の変更 { 旧: self.チャンク一辺, 新: 新一辺 })
    }

    /// 見送りフレーム数はレンダラーの計器であり配線は保持しないため、呼出し側が渡す。
    pub(super) fn toストリーミング要約(&self, 見送りフレーム数: u64) -> ストリーミング要約 {
        self.計測.toストリーミング要約(self.調停.転送量(), self.上限, 見送りフレーム数, self.地形lod.段別の束数())
    }

    /// そのフレームで各描画束が描く詳細段の受け皿を、描画入力が借用している間だけ預ける。ここに無い束は最詳細段を描く。
    /// 預けるのは、描画入力が借りる選択を配線の借用から切り離し、材料を貸している描画が持つ値として貸すためである。確保した容量は返すときに配線へ戻り、次の描画へ持ち越される。
    pub(super) fn 地形詳細段選択を預かる(&mut self) -> Vec<blitz_render::地形詳細段選択> {
        self.地形lod.束別選択を預ける()
    }

    pub(super) fn 地形詳細段選択を返す(&mut self, 受け皿: Vec<blitz_render::地形詳細段選択>) {
        self.地形lod.束別選択を戻す(受け皿);
    }
}
