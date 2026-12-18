//! @external @rejected メッシュの境界箱: 1つのメッシュが占める軸平行の直方体。アクセサが宣言する頂点位置の最小と最大から読み、バッファ実体は読まない。
//!
//! `gltf::Primitive::bounding_box`を呼ばないのは、頂点位置の属性が無いglTFと最小・最大の宣言が欠けたglTFでその関数がpanicするためである。
//! 部品の読みは壊れた入力を読まされる側であり、壊れ方は型付きの理由で返さなければならない。

use super::境界箱の読み取りerror::境界箱の読み取りError;
pub(crate) struct メッシュの境界箱 {
    最小: [f32; 3],
    最大: [f32; 3],
}

impl メッシュの境界箱 {
    /// @explain メッシュの全プリミティブの箱を合わせた1つの箱を読む。
    pub(crate) fn try_メッシュのアクセサの宣言から読む(メッシュ: &gltf::Mesh<'_>) -> Result<Self, 境界箱の読み取りError> {
        let mut 合わせた箱: Option<Self> = None;
        for プリミティブ in メッシュ.primitives() {
            let 箱 = Self::try_プリミティブのアクセサの宣言から読む(&プリミティブ)?;
            合わせた箱 = Some(match 合わせた箱 {
                Some(これまで) => これまで.合わせる(&箱),
                None => 箱,
            });
        }
        合わせた箱.ok_or(境界箱の読み取りError::プリミティブが1つも無い)
    }

    pub(crate) fn 最小の成分(&self) -> [f32; 3] {
        self.最小
    }

    pub(crate) fn 最大の成分(&self) -> [f32; 3] {
        self.最大
    }

    fn 合わせる(&self, 他: &Self) -> Self {
        let mut 最小 = self.最小;
        let mut 最大 = self.最大;
        for 軸 in 0..3 {
            最小[軸] = 最小[軸].min(他.最小[軸]);
            最大[軸] = 最大[軸].max(他.最大[軸]);
        }
        Self { 最小, 最大 }
    }

    fn try_プリミティブのアクセサの宣言から読む(プリミティブ: &gltf::Primitive<'_>) -> Result<Self, 境界箱の読み取りError> {
        let 位置アクセサ = プリミティブ.get(&gltf::Semantic::Positions).ok_or(境界箱の読み取りError::頂点位置の属性が無い)?;
        Ok(Self {
            最小: try_宣言を3つの小数として読む(位置アクセサ.min())?,
            最大: try_宣言を3つの小数として読む(位置アクセサ.max())?,
        })
    }
}

fn try_宣言を3つの小数として読む(宣言: Option<gltf::json::Value>) -> Result<[f32; 3], 境界箱の読み取りError> {
    let 値 = 宣言.ok_or(境界箱の読み取りError::頂点位置の最小か最大の宣言が無い)?;
    gltf::json::deserialize::from_value(値).map_err(|_エラー| 境界箱の読み取りError::頂点位置の最小か最大を3つの小数として読めない)
}
