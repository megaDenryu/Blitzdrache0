//! @contract @explain glTFファイルを開き、glTFとバッファ実体を解決した中間表現を作る。
//! gltf型はこの構造体の内部にのみ現れ、asset公開APIには出さない。

use std::path::PathBuf;

use blitz_file::{絶対ディレクトリパス, 絶対ファイルパス};

use crate::error::{ソースのglTFのparseError, ソースのglTFのreadError, ソースのファイルのreadError};

use super::buffer::try_readバッファlist;

/// @coupled @explain 解析済みのglTFと、解決済みのバッファ実体。ロード処理専用の中間表現。
/// `参照ファイル一覧` は主ファイルと外部バッファファイルのパス(この時点でテクスチャの
/// 外部ファイルは未確定のため含まない。呼び出し元の`loader::mod`が最終的に合成する)。
pub(super) struct 読み込んだGltf {
    pub(super) document: gltf::Document,
    pub(super) 基準ディレクトリ: 絶対ディレクトリパス,
    pub(super) バッファ一覧: Vec<Vec<u8>>,
    pub(super) 参照ファイル一覧: Vec<PathBuf>,
}

/// @external @explain @contract .gltf(JSON+外部バッファ)と.glb(バイナリ埋め込み)の両方を読む。
/// 形式の判別は`gltf::Gltf::from_slice`のマジックバイト判定に委ねる。
///
/// 前提: glTFが `uri` で指すバッファと画像はglTFの決め事に従ってglTFファイルの入っているディレクトリからの相対で読むため、基準ディレクトリにそのディレクトリを持つ。
pub(super) fn try_gltfを開く(ファイル: &絶対ファイルパス) -> Result<読み込んだGltf, ソースのglTFのreadError> {
    let バイト列 = ファイル.try_readバイト列().map_err(|原因| ソースのファイルのreadError::読めない { ファイル: ファイル.clone(), 原因 })?;
    let gltf::Gltf { document, blob } = gltf::Gltf::from_slice(&バイト列).map_err(ソースのglTFのparseError::from解析の原因)?;

    let 基準ディレクトリ = ファイル.親のディレクトリ();
    let (バッファ一覧, バッファ参照パス一覧) = try_readバッファlist(&document, &基準ディレクトリ, blob)?;

    let mut 参照ファイル一覧 = vec![ファイル.外部の道具へ渡すパス().to_path_buf()];
    参照ファイル一覧.extend(バッファ参照パス一覧);

    Ok(読み込んだGltf {
        document,
        基準ディレクトリ,
        バッファ一覧,
        参照ファイル一覧,
    })
}

/// @contract @purpose glTFの先頭のメッシュを返す。メッシュが無いglTFと、プリミティブを1つも持たない先頭のメッシュは、焼けないので拒む。
/// `読み込んだGltf` 全体でなく `gltf::Document` だけを借りるのは、呼び出し側が借りたメッシュを使ったまま、読み込んだGltfの参照ファイル一覧を取り出せるようにするためである。
pub(super) fn try_先頭メッシュ(document: &gltf::Document) -> Result<gltf::Mesh<'_>, ソースのglTFのreadError> {
    let 先頭メッシュ = document.meshes().next().ok_or(ソースのglTFのreadError::メッシュなし)?;
    if 先頭メッシュ.primitives().next().is_none() {
        return Err(ソースのglTFのreadError::プリミティブなし);
    }
    Ok(先頭メッシュ)
}
