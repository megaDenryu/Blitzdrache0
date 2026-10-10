//! インスタンス群の原型をソースglTFから読み取る工程。受け取るのはカタログと安定ID、返すのは段番号順のメッシュLOD列と共有マテリアルである。
//! glTFが並べた描画対象(メッシュ)の順序をそのまま段番号順として読み、先頭を最詳細段とする。
//! メッシュ簡略化をコンパイラが行わないのは、どこまで落とすかが絵の判断であってコンパイラの判断ではないためである。
//! 段の中身はソースが与え、コンパイラは受け取った列を検証して焼くことに徹する。
//! 参照: `_doc/設計/植生インスタンスと物量計測.md`「個体別LOD」

use std::path::PathBuf;

use blitz_engine::{アセットID, メッシュデータ, 材質集合};

use super::document::開いた文書;
use super::{archetype_material, document, material_slots, mesh};
use crate::error::アセットのコンパイルError;
use crate::scene_compiler::ソースアセットのコンパイル係;
use crate::texture_storage::テクスチャ格納の方式;

/// 原型1件ぶんの読取結果。段一覧が空になることはこの工程が拒むため、受け取った側は非空として扱ってよい。
pub struct 原型ソース {
    pub 段一覧: Vec<メッシュデータ>,
    pub 材質集合: 材質集合,
    pub 参照ファイル一覧: Vec<PathBuf>,
}

impl ソースアセットのコンパイル係<'_> {
    pub fn try_原型ソースを読み込む(&self, id: &アセットID) -> Result<原型ソース, アセットのコンパイルError> {
        let パス = self.try_安定idが指すソースのファイルを参照する(id)?;
        let 文書 = document::try_文書を開く(パス)?;
        let (段一覧, 材質集合, 材質参照ファイル一覧) = try_文書から取り出す(&文書, self.テクスチャ格納の方式())?;
        let mut 参照ファイル一覧 = 文書.参照ファイル一覧;
        参照ファイル一覧.extend(材質参照ファイル一覧);
        Ok(原型ソース {
            段一覧, 材質集合, 参照ファイル一覧
        })
    }
}

/// 段一覧と材質集合を1回の走査で取り出す。材質集合が要素1件になるのは、群の全個体が1つのマテリアルを共有することを
/// `archetype_material`が先に検査するためであり、スロットの語彙は全段のプリミティブから作る。
/// 原型はスキニングの対象にしないため、スキンは読まない(スキン頂点属性を持つ段は`原型::生成する`が拒む)。
fn try_文書から取り出す(文書: &開いた文書, 格納の方式: テクスチャ格納の方式) -> Result<(Vec<メッシュデータ>, 材質集合, Vec<PathBuf>), アセットのコンパイルError> {
    archetype_material::try_全段が同じ描画条件かを検査する(&文書.document)?;
    if 文書.document.meshes().next().is_none() {
        return Err(アセットのコンパイルError::メッシュなし);
    }
    let 材質スロット = material_slots::try_解決する(文書, 文書.document.meshes(), 格納の方式)?;
    let mut 段一覧 = Vec::new();
    for メッシュ in 文書.document.meshes() {
        段一覧.push(mesh::try_メッシュデータを取り出す(文書, &メッシュ, None, &材質スロット.語彙)?);
    }
    Ok((段一覧, 材質スロット.材質集合, 材質スロット.参照ファイル一覧))
}
