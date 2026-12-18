//! @purpose @explain @see インスタンス群の原型をソースglTFから読み取る工程。受け取るのはカタログと安定ID、返すのは詳細段番号順のメッシュLOD列と共有マテリアルである。
//! glTFが並べた描画対象(メッシュ)の順序をそのまま詳細段番号順として読み、先頭を最詳細段とする。
//! メッシュ簡略化をコンパイラが行わないのは、どこまで落とすかが絵の判断であってコンパイラの判断ではないためである。
//! 詳細段の中身はソースが与え、コンパイラは受け取った列を検査して焼くことに徹する。
//! 参照: `_doc/設計/植生インスタンスと物量計測.md`「個体別LOD」

use std::path::PathBuf;

use blitz_engine::{アセットID, メッシュデータ, 材質集合};

use super::document::読み込んだGltf;
use super::ソースアセットの読み込み係def::ソースアセットの読み込み係;
use super::{archetype_material, document, mesh, 材質スロット};
use crate::error::ソースのglTFのreadError;
use crate::テクスチャの格納::テクスチャ格納の方式;

/// @contract 原型1件ぶんの読取結果。詳細段一覧が空になることはこの工程が拒むため、受け取った側は非空として扱ってよい。
pub struct 原型ソース {
    pub 詳細段一覧: Vec<メッシュデータ>,
    pub 材質集合: 材質集合,
    pub 参照ファイル一覧: Vec<PathBuf>,
}

impl 原型ソース {
    /// @explain 共有する材質集合を差し替えた原型ソースを返す。群の共有マテリアルを原型のglTFの宣言から選び直す呼び出し側(地形へ同居させる植生)が使う。
    #[must_use]
    pub fn with材質集合(self, 材質集合: 材質集合) -> Self {
        Self { 材質集合, ..self }
    }

    /// @contract 最詳細段(先頭の詳細段)の複製を返す。詳細段一覧が空にならないことは読み取りが保証する。
    pub fn 最詳細段を複製する(&self) -> メッシュデータ {
        match self.詳細段一覧.first() {
            Some(メッシュ) => メッシュ.clone(),
            None => panic!("原型ソースの詳細段一覧が空であるという不変条件に違反した"),
        }
    }
}

impl ソースアセットの読み込み係<'_> {
    pub fn try_原型ソースを読み込む(&self, id: &アセットID) -> Result<原型ソース, ソースのglTFのreadError> {
        let パス = self.try_安定idが指すソースのファイルを参照する(id)?;
        let gltf = document::try_gltfを開く(パス)?;
        let (詳細段一覧, 材質集合, 材質参照ファイル一覧) = try_gltfから取り出す(&gltf, self.テクスチャ格納の方式)?;
        let mut 参照ファイル一覧 = gltf.参照ファイル一覧;
        参照ファイル一覧.extend(材質参照ファイル一覧);
        Ok(原型ソース {
            詳細段一覧, 材質集合, 参照ファイル一覧
        })
    }
}

/// @coupled @explain 詳細段一覧と材質集合を1回の走査で取り出す。材質集合が要素1件になるのは、群の全個体が1つのマテリアルを共有することを
/// `archetype_material`が先に検査するためであり、スロットの語彙は全詳細段のプリミティブから作る。
/// 原型はスキニングの対象にしないため、スキンは読まない(スキン頂点属性を持つ詳細段は`原型::try_new`が拒む)。
fn try_gltfから取り出す(gltf: &読み込んだGltf, 格納の方式: テクスチャ格納の方式) -> Result<(Vec<メッシュデータ>, 材質集合, Vec<PathBuf>), ソースのglTFのreadError> {
    archetype_material::try_全詳細段が同じ描画条件かを検査する(&gltf.document)?;
    if gltf.document.meshes().next().is_none() {
        return Err(ソースのglTFのreadError::メッシュなし);
    }
    let 材質スロット = 材質スロット::try_解決する(gltf, gltf.document.meshes(), 格納の方式)?;
    let mut 詳細段一覧 = Vec::new();
    for メッシュ in gltf.document.meshes() {
        詳細段一覧.push(mesh::try_gltfからメッシュデータを作る(gltf, &メッシュ, None, &材質スロット.語彙)?);
    }
    Ok((詳細段一覧, 材質スロット.材質集合, 材質スロット.参照ファイル一覧))
}
