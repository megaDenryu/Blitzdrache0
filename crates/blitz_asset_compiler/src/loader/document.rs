//! glTFファイルを開き、文書とバッファ実体を解決した中間表現を作る。
//! gltf型はこの構造体の内部にのみ現れ、asset公開APIには出さない。

use std::path::PathBuf;

use blitz_file::{絶対ディレクトリパス, 絶対ファイルパス};

use crate::error::ソースのglTFの読み取りError;

use super::buffer::try_バッファ一覧を解決する;

/// 解析済みのglTF文書と、解決済みのバッファ実体。ロード処理専用の中間表現。
/// `参照ファイル一覧` は主ファイルと外部バッファファイルのパス(この時点でテクスチャの
/// 外部ファイルは未確定のため含まない。呼び出し元の`loader::mod`が最終的に合成する)。
pub(super) struct 開いた文書 {
    pub(super) document: gltf::Document,
    pub(super) 基準ディレクトリ: 絶対ディレクトリパス,
    pub(super) バッファ一覧: Vec<Vec<u8>>,
    pub(super) 参照ファイル一覧: Vec<PathBuf>,
}

/// .gltf(JSON+外部バッファ)と.glb(バイナリ埋め込み)の両方を読む。
/// 形式の判別は`gltf::Gltf::from_slice`のマジックバイト判定に委ねる。
///
/// 前提: 文書が `uri` で指すバッファと画像はglTFの決め事に従って文書の入っているディレクトリからの相対で読むため、基準ディレクトリにそのディレクトリを持つ。
pub(super) fn try_文書を開く(ファイル: &絶対ファイルパス) -> Result<開いた文書, ソースのglTFの読み取りError> {
    let バイト列 = ファイル.try_読む().map_err(|誤り| ソースのglTFの読み取りError::ファイル読込失敗(format!("{ファイル}: {誤り}")))?;
    let gltf::Gltf { document, blob } = gltf::Gltf::from_slice(&バイト列).map_err(|誤り| ソースのglTFの読み取りError::解析失敗(誤り.to_string()))?;

    let 基準ディレクトリ = ファイル.親のディレクトリ();
    let (バッファ一覧, バッファ参照パス一覧) = try_バッファ一覧を解決する(&document, &基準ディレクトリ, blob)?;

    let mut 参照ファイル一覧 = vec![ファイル.外部の道具へ渡すパス().to_path_buf()];
    参照ファイル一覧.extend(バッファ参照パス一覧);

    Ok(開いた文書 {
        document,
        基準ディレクトリ,
        バッファ一覧,
        参照ファイル一覧,
    })
}

/// 文書の先頭のメッシュを返す。メッシュが無い文書と、プリミティブを1つも持たない先頭のメッシュは、焼けないので拒む。
/// `開いた文書` 全体でなく `gltf::Document` だけを借りるのは、呼び出し側が借りたメッシュを使ったまま、開いた文書の参照ファイル一覧を取り出せるようにするためである。
pub(super) fn try_先頭メッシュを取り出す(document: &gltf::Document) -> Result<gltf::Mesh<'_>, ソースのglTFの読み取りError> {
    let 先頭メッシュ = document.meshes().next().ok_or(ソースのglTFの読み取りError::メッシュなし)?;
    if 先頭メッシュ.primitives().next().is_none() {
        return Err(ソースのglTFの読み取りError::プリミティブなし);
    }
    Ok(先頭メッシュ)
}
