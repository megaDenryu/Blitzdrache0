//! メッシュ頂点属性: エンジン中立のCPU側頂点データ。GPU境界型ではないため
//! reprは不要（レンダラー側で改めてGPU境界型に変換する）。

use super::メッシュ頂点属性の生成errordef::メッシュ頂点属性の生成Error;

/// 位置・法線・接線・UVを持つ1頂点分の属性(判断25: 法線マップ用に接線を追加)。
///
/// glTFにNORMAL属性が無い場合は面積重みスムース法線を計算して充填し、TANGENT属性が
/// 無い場合は確定済み法線に直交する任意の接線(w=+1)を構成する(判断46)。
/// 構築後は値が変わらない。位置・法線・接線の成分は有限である。接線のw成分は従法線の向き(±1)を持つ。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct メッシュ頂点属性 {
    位置: [f32; 3],
    法線: [f32; 3],
    接線: [f32; 4], // UVのU方向に沿った表面ベクトル。w成分は従法線の向き(±1)
    uv: [f32; 2],
}

impl Default for メッシュ頂点属性 {
    /// 原点・上向きの法線・x向きの接線(w=+1)・UVの原点を持つ頂点。
    fn default() -> Self {
        Self { 位置: [0.0; 3], 法線: [0.0, 1.0, 0.0], 接線: [1.0, 0.0, 0.0, 1.0], uv: [0.0; 2] }
    }
}

impl メッシュ頂点属性 {
    /// 位置だけを替えた頂点を作る。非有限の成分があれば拒む。
    pub fn try_with位置(&self, 位置: [f32; 3]) -> Result<Self, メッシュ頂点属性の生成Error> {
        if !位置.iter().all(|成分| 成分.is_finite()) {
            return Err(メッシュ頂点属性の生成Error::位置が非有限);
        }
        Ok(Self { 位置, ..*self })
    }

    /// 法線だけを替えた頂点を作る。非有限の成分があれば拒む。
    pub fn try_with法線(&self, 法線: [f32; 3]) -> Result<Self, メッシュ頂点属性の生成Error> {
        if !法線.iter().all(|成分| 成分.is_finite()) {
            return Err(メッシュ頂点属性の生成Error::法線が非有限);
        }
        Ok(Self { 法線, ..*self })
    }

    /// 接線だけを替えた頂点を作る。非有限の成分があれば拒む。
    pub fn try_with接線(&self, 接線: [f32; 4]) -> Result<Self, メッシュ頂点属性の生成Error> {
        if !接線.iter().all(|成分| 成分.is_finite()) {
            return Err(メッシュ頂点属性の生成Error::接線が非有限);
        }
        Ok(Self { 接線, ..*self })
    }

    /// UVだけを替えた頂点を作る。UVは検査しない。
    pub fn with_uv(&self, uv: [f32; 2]) -> Self {
        Self { uv, ..*self }
    }

    pub fn 位置(&self) -> [f32; 3] {
        self.位置
    }

    pub fn 法線(&self) -> [f32; 3] {
        self.法線
    }

    pub fn 接線(&self) -> [f32; 4] {
        self.接線
    }

    pub fn uv(&self) -> [f32; 2] {
        self.uv
    }
}
