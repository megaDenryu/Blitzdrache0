//! ミュシャ風の装飾: エディターの画面が1つ持つ、植物の成長の時計・揺れの切り替え・描き直しの求め・枠と部品の装飾の描き手の持ち主。
//!
//! 成長の時計と揺れの切り替えは、全部の区画の植物が同じ値を読むので区画ごとでなく1つ持つ。描き直しを求めるかもこの2つだけで決まる。
//! 描き手は描画1回ぶんの値を受けて作り直し、描画をまたぐ飾りの図形の控えと植物の絵の控えだけを `Arc<Mutex<…>>` で描き手と分け合う。
//! 層6は装飾の中身を知らず、エディターの画面が見せるメソッドだけを呼ぶ。
//! 参照: `_doc/設計/ミュシャ風の装飾/任務Cの設計.md` の節1・節2と判断1・判断4・判断5。

#[path = "ミュシャ風の装飾def/パネルごとの植物の絵の控えmapdef.rs"]
mod パネルごとの植物の絵の控えmapdef;
#[path = "ミュシャ風の装飾def/成長の時計def.rs"]
mod 成長の時計def;
#[path = "ミュシャ風の装飾def/揺れの切り替えdef.rs"]
mod 揺れの切り替えdef;
#[path = "ミュシャ風の装飾def/植物の置き場def.rs"]
mod 植物の置き場def;
#[path = "ミュシャ風の装飾def/植物を置く場面def.rs"]
mod 植物を置く場面def;
#[path = "ミュシャ風の装飾def/枠の入力を作る.rs"]
mod 枠の入力を作る;
#[path = "ミュシャ風の装飾def/枠の装飾の描き手def.rs"]
mod 枠の装飾の描き手def;
#[path = "ミュシャ風の装飾def/描画1回の値def.rs"]
mod 描画1回の値def;
#[path = "ミュシャ風の装飾def/部品の装飾の描き手def.rs"]
mod 部品の装飾の描き手def;
#[path = "ミュシャ風の装飾def/飾りの矩形へ写す.rs"]
mod 飾りの矩形へ写す;

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use blitz_art_nouveau_ornament_egui::飾りの図形の控え::{描画の番号, 飾りの図形の控え};
use sengen_egui::{枠の描き手, 部品の描き手};

use crate::パネルの番号;
use パネルごとの植物の絵の控えmapdef::パネルごとの植物の絵の控えMap;
use 成長の時計def::成長の時計;
use 揺れの切り替えdef::揺れの切り替え;
use 描画1回の値def::描画1回の値;
use 枠の装飾の描き手def::枠の装飾の描き手;
use 部品の装飾の描き手def::部品の装飾の描き手;

const 描き直しの間隔: Duration = Duration::from_nanos(1_000_000_000 / 30); // 30分の1秒

/// ミュシャ風の装飾とは、成長の時計と揺れの切り替えと描画の番号と、描き手と分け合う飾りの図形の控えと植物の絵の控えを持つ、装飾の持ち主のことである。
/// 揺れの既定は切であり、保存しない。
#[derive(Debug)]
pub struct ミュシャ風の装飾 {
    時計: 成長の時計,
    揺れ: 揺れの切り替え,
    番号: 描画の番号,
    飾りの控え: Arc<Mutex<飾りの図形の控え>>,
    植物の控え: Arc<Mutex<パネルごとの植物の絵の控えMap>>,
}

impl Default for ミュシャ風の装飾 {
    fn default() -> Self {
        Self::new()
    }
}

impl ミュシャ風の装飾 {
    /// 成長度0・揺れは切・空の控えで作る。
    pub fn new() -> Self {
        Self {
            時計: 成長の時計::default(),
            揺れ: 揺れの切り替え::default(),
            番号: 描画の番号::最初(),
            飾りの控え: Arc::default(),
            植物の控え: Arc::default(),
        }
    }

    /// 描画のたびに1回、描く前に呼ぶ。描画の番号を1つ進め、成長の時計を進める。
    pub fn update描く前の時刻(&mut self, 今: Instant) {
        self.番号 = self.番号.次();
        self.時計.update描く前の時刻(今);
    }

    /// 揺れの切り替えを、入と切で入れ替える。
    pub fn 揺れを切り替える(&mut self) {
        self.揺れ = self.揺れ.入れ替える();
    }

    /// 育っているか揺らしているなら30分の1秒、どちらでもなければ無い。直ちに描き直す求めは返さない。
    pub fn 描き直しを待つ時間(&self) -> Option<Duration> {
        (self.時計.育っているか() || self.揺れ.揺らすか()).then_some(描き直しの間隔)
    }

    /// 描画1回ぶんの値を持つ、枠の装飾の描き手。
    pub fn 枠の描き手(&self) -> Arc<dyn 枠の描き手<パネルの番号>> {
        let 値 = 描画1回の値::from成長度と揺れと番号(self.時計.成長度(), self.揺れ.to場面の揺れ(self.時計.経過秒()), self.番号);
        Arc::new(枠の装飾の描き手::new(値, Arc::clone(&self.飾りの控え), Arc::clone(&self.植物の控え)))
    }

    /// 描画1回ぶんの値を持つ、部品の装飾の描き手。
    pub fn 部品の描き手(&self) -> Arc<dyn 部品の描き手> {
        Arc::new(部品の装飾の描き手::new(Arc::clone(&self.飾りの控え), self.番号))
    }
}
