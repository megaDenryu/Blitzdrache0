//! @explain 読んだプリミティブ: glTF のメッシュのプリミティブ1つから読んだ、頂点の位置・三角形・TEXCOORD_0。継ぎ目をまとめる前の、glTF の頂点の番号のままの値である。

use blitz_design::{MValueObject, M不変Data};
use gltf::{
    Accessor, Primitive, Semantic,
    accessor::{DataType, Dimensions},
};

use crate::三角形の並べ方::並べる;
use crate::{メッシュのreadError, 解決したバッファ};

/// @explain @contract 読んだプリミティブとは、三角形のプリミティブ1つの、位置(f32 の3成分で有限)・三角形の索引の組・TEXCOORD_0(有れば。位置と同じ数で有限)のことである。索引は、頂点の数より小さいことを確認してある。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 読んだプリミティブ {
    位置list: Vec<[f32; 3]>,
    三角形list: Vec<[u32; 3]>,
    uvlist: Option<Vec<[f32; 2]>>,
}

impl M不変Data for 読んだプリミティブ {}
impl MValueObject for 読んだプリミティブ {}

impl 読んだプリミティブ {
    /// @explain プリミティブの位置・索引・TEXCOORD_0 を読む。読めなければ、メッシュの名前を添えて断る。
    pub(crate) fn try_read(プリミティブ: &Primitive, バッファ: &解決したバッファ, メッシュ名: &str) -> Result<Self, メッシュのreadError> {
        let 名前 = || メッシュ名.to_owned();
        let 位置を読めない = || メッシュのreadError::位置を読めない { メッシュ名: 名前() };
        let 位置のaccessor = プリミティブ.get(&Semantic::Positions).ok_or_else(|| メッシュのreadError::位置が無い { メッシュ名: 名前() })?;
        if 位置のaccessor.data_type() != DataType::F32 || 位置のaccessor.dimensions() != Dimensions::Vec3 {
            return Err(位置を読めない());
        }
        let 読み手 = プリミティブ.reader(move |buffer| バッファ.中身(buffer.index()));
        let 位置list: Vec<[f32; 3]> = 読み手.read_positions().ok_or_else(位置を読めない)?.collect();
        if 位置list.iter().flatten().any(|成分| !成分.is_finite()) {
            return Err(メッシュのreadError::位置が有限でない { メッシュ名: 名前() });
        }
        let 索引を読めない = || メッシュのreadError::索引を読めない { メッシュ名: 名前() };
        let 索引list: Vec<u32> = match プリミティブ.indices() {
            Some(accessor) if !索引のaccessorか(&accessor) => return Err(索引を読めない()),
            Some(_) => 読み手.read_indices().ok_or_else(索引を読めない)?.into_u32().collect(),
            None => (0..u32::try_from(位置list.len()).map_err(|_| 位置を読めない())?).collect(),
        };
        if let Some(範囲外の索引) = 索引list.iter().find(|索引| !usize::try_from(**索引).is_ok_and(|添字| 添字 < 位置list.len())) {
            return Err(メッシュのreadError::索引が範囲の外 {
                メッシュ名: 名前(),
                索引: *範囲外の索引,
                頂点の数: 位置list.len(),
            });
        }
        let 三角形list = 並べる(プリミティブ.mode(), &索引list).ok_or_else(|| メッシュのreadError::三角形の索引の数が3の倍数でない {
            メッシュ名: 名前(), 索引の数: 索引list.len()
        })?;
        let uvを読めない = || メッシュのreadError::UVを読めない { メッシュ名: 名前() };
        let uvlist = match プリミティブ.get(&Semantic::TexCoords(0)) {
            None => None,
            Some(accessor) if !uvのaccessorか(&accessor) => return Err(uvを読めない()),
            Some(_) => {
                let 値list: Vec<[f32; 2]> = 読み手.read_tex_coords(0).ok_or_else(uvを読めない)?.into_f32().collect();
                if 値list.len() != 位置list.len() || 値list.iter().flatten().any(|成分| !成分.is_finite()) {
                    return Err(uvを読めない());
                }
                Some(値list)
            }
        };
        Ok(Self { 位置list, 三角形list, uvlist })
    }

    /// @explain glTF の頂点の位置の列。
    pub(crate) fn 位置list(&self) -> &[[f32; 3]] {
        &self.位置list
    }

    /// @explain glTF の頂点の番号で書いた三角形の列。
    pub(crate) fn 三角形list(&self) -> &[[u32; 3]] {
        &self.三角形list
    }

    /// @external glTF の頂点ごとの TEXCOORD_0。無ければ None を返す。v は glTF のまま(画像の左上が原点で下へ増える)である。
    pub(crate) fn uvlist(&self) -> Option<&[[f32; 2]]> {
        self.uvlist.as_deref()
    }
}

// @external 索引として読める accessor(スカラーの符号なし整数)か。`gltf` の読み手は、これ以外の型を読むと panic するため、先に確認する。
fn 索引のaccessorか(accessor: &Accessor) -> bool {
    accessor.dimensions() == Dimensions::Scalar && matches!(accessor.data_type(), DataType::U8 | DataType::U16 | DataType::U32)
}

// @external TEXCOORD_0 として読める accessor(2成分で、f32 か正規化した符号なし整数)か。`gltf` の読み手は、これ以外の型を読むと panic するため、先に確認する。
fn uvのaccessorか(accessor: &Accessor) -> bool {
    accessor.dimensions() == Dimensions::Vec2 && matches!(accessor.data_type(), DataType::F32 | DataType::U8 | DataType::U16)
}
