//! eguiのテクスチャの差分を、レンダラーのUIテクスチャの登録・部分の書き換え・削除へ写す。CPU側にテクスチャの全体像を鏡として保持する。
//! 部分の差分(`pos: Some`)は部分の書き換えのまま渡し、全体へ畳んだ登録へ変えない。登録はレンダラーがテクスチャを作り直し、転送の完了を待つためである。
//! 寸法の変わらない全体の差分(`pos: None`。見下ろし図の下地の差し替えなど)も、全体を覆う部分の書き換えとして渡す。
//! 登録は、eguiがテクスチャごとに指定した補間(拡大と縮小のそれぞれが最近傍か線形か)を運ぶ。部分の書き換えは補間を運ばず、登録のときの補間で描く。
//! 鏡を持ち続けるのは、鏡の無い画像へ部分の差分が届く誤りを見分け、寸法の変わらない差し替えかを判定するためである。

use std::collections::HashMap;

use super::uiテクスチャの更新の定義::UIテクスチャの更新;
use super::テクスチャの補間の変換;
use super::テクスチャ識別子の変換;
use super::画像の部分更新の定義::{画像の書き込み位置, 画像の部分更新};

// 1枚のUIテクスチャの全体像。差分を書き込まれ、登録のたびに全体の素材を作る。
struct 鏡像 {
    幅: usize,
    高さ: usize,
    rgba8: Vec<u8>,
}

impl 鏡像 {
    fn 全体の画像から作る(画像: 画像の部分更新) -> Self {
        let [幅, 高さ] = 画像.寸法();
        Self {
            幅, 高さ, rgba8: 画像.画素を引き取る()
        }
    }

    fn 寸法(&self) -> [usize; 2] {
        [self.幅, self.高さ]
    }

    fn 部分を書き込む(&mut self, 位置: 画像の書き込み位置, 部分更新: &画像の部分更新) {
        let [パッチ幅, パッチ高さ] = 部分更新.寸法();
        let [x, y] = 位置.位置();
        for 行 in 0..パッチ高さ {
            let 全体開始位置 = ((y + 行) * self.幅 + x) * 4;
            let パッチ開始位置 = 行 * パッチ幅 * 4;
            self.rgba8[全体開始位置..全体開始位置 + パッチ幅 * 4].copy_from_slice(&部分更新.rgba8()[パッチ開始位置..パッチ開始位置 + パッチ幅 * 4]);
        }
    }

    fn uiテクスチャ素材を作る(&self) -> Result<blitz_render::UIテクスチャ素材, blitz_render::UIテクスチャ素材エラー> {
        blitz_render::UIテクスチャ素材::生成する(画素数をu32へ変換する(self.幅), 画素数をu32へ変換する(self.高さ), self.rgba8.clone())
    }
}

pub(super) struct テクスチャミラー {
    表: HashMap<egui::TextureId, 鏡像>,
}

impl テクスチャミラー {
    pub(super) fn 生成する() -> Self {
        Self { 表: HashMap::new() }
    }

    // 差分1件を鏡へ反映し、レンダラーへ送る更新を作る。鏡の寸法と同じ全体の差分と、鏡のある画像への部分の差分は部分の書き換えになり、それ以外は登録になる。
    fn 反映して更新を作る(&mut self, id: egui::TextureId, 差分: &egui::epaint::ImageDelta) -> Result<UIテクスチャの更新, blitz_render::UIテクスチャ素材エラー> {
        let パッチ = 画像の部分更新::生成する(差分.image.size(), 画像データをrgba8へ変換する(&差分.image)).unwrap_or_else(|誤り| panic!("eguiの画像の画素数が寸法と合わない(eguiのColorImageの不変条件が破れた): {誤り}"));
        let 識別子 = テクスチャ識別子の変換::eguiのテクスチャidをuiテクスチャidへ変換する(id);
        let 書き込み位置 = match (差分.pos, self.表.get(&id)) {
            (Some(位置), Some(_)) => Some(位置),
            (None, Some(鏡)) if 鏡.寸法() == パッチ.寸法() => Some([0, 0]),
            _ => None,
        };
        let Some(位置) = 書き込み位置 else {
            let 鏡 = 鏡像::全体の画像から作る(パッチ);
            let 素材 = 鏡.uiテクスチャ素材を作る()?;
            self.表.insert(id, 鏡);
            let 補間 = テクスチャの補間の変換::eguiの補間の指定をuiテクスチャの補間へ変換する(差分.options);
            return Ok(UIテクスチャの更新::登録(識別子, 素材, 補間));
        };
        if let Some(鏡) = self.表.get_mut(&id) {
            鏡.部分を書き込む(画像の書き込み位置::生成する(位置), &パッチ);
        }
        let [幅, 高さ] = パッチ.寸法();
        let 素材 = blitz_render::UIテクスチャ素材::生成する(画素数をu32へ変換する(幅), 画素数をu32へ変換する(高さ), パッチ.画素を引き取る())?;
        let 位置 = blitz_render::UIテクスチャの書き込み位置::生成する(画素数をu32へ変換する(位置[0]), 画素数をu32へ変換する(位置[1]));
        Ok(UIテクスチャの更新::部分の書き換え(識別子, 位置, 素材))
    }

    // 差分の登録(部分更新を含む)を鏡へ反映して更新へ写し、続けて削除を写す。並びはeguiの差分の並びを保つ。
    pub(super) fn 差分を反映して更新の列を作る(&mut self, 差分: &egui::TexturesDelta) -> Result<Vec<UIテクスチャの更新>, blitz_render::UIテクスチャ素材エラー> {
        let mut 更新の列 = Vec::with_capacity(差分.set.len() + 差分.free.len());
        for (id, 画像の差分) in &差分.set {
            更新の列.push(self.反映して更新を作る(*id, 画像の差分)?);
        }
        for id in &差分.free {
            self.表.remove(id);
            更新の列.push(UIテクスチャの更新::削除(テクスチャ識別子の変換::eguiのテクスチャidをuiテクスチャidへ変換する(*id)));
        }
        Ok(更新の列)
    }
}

// テクスチャの寸法と位置(egui由来、実運用でu32に収まる)をu32へ変換する。
fn 画素数をu32へ変換する(値: usize) -> u32 {
    u32::try_from(値).unwrap_or_else(|_| panic!("UIテクスチャの寸法か位置がu32に収まらない: {値}"))
}

fn 画像データをrgba8へ変換する(データ: &egui::ImageData) -> Vec<u8> {
    match データ {
        egui::ImageData::Color(画像) => 画像.pixels.iter().flat_map(|色| 色.to_array()).collect(),
    }
}

#[cfg(test)]
#[path = "テクスチャミラーの定義/鏡像の試験.rs"]
mod 鏡像の試験;
