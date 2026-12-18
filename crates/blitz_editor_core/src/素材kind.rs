//! @explain @purpose 素材Kind: エディターのエクスプローラーが生の素材として種類を見せるファイルの種類と、拡張子からその種類を検索する表。
//!
//! 表は1か所に書いた宣言的なデータである。木の種類の判定(Web の契約)と、新しいプロジェクトの `.gitattributes` の行(層6)が、どちらもこの表を読む。素材の拡張子を足し引きするときは、表の1行だけを書き換える。
//! 拡張子の照合は大文字と小文字を区別しない(`.PNG` も画像)。`gltf` と `bin` を入れるのは、外の道具で書き出したテキストの素材(glTF の JSON と共有のバッファ)も、アセットとして Git LFS で管理するためである。

use blitz_design::{MValueObject, M不変Data};

use crate::{ファイルの拡張子, プロジェクトフォルダーの中のファイルの位置};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 素材Kind {
    画像,
    動画,
    音,
    モデル,
    地形,
    フォント,
}

impl M不変Data for 素材Kind {}
impl MValueObject for 素材Kind {}

const 拡張子と素材の対応表: &[(ファイルの拡張子, 素材Kind)] = &[
    (ファイルの拡張子::new("png"), 素材Kind::画像),
    (ファイルの拡張子::new("jpg"), 素材Kind::画像),
    (ファイルの拡張子::new("jpeg"), 素材Kind::画像),
    (ファイルの拡張子::new("tga"), 素材Kind::画像),
    (ファイルの拡張子::new("bmp"), 素材Kind::画像),
    (ファイルの拡張子::new("gif"), 素材Kind::画像),
    (ファイルの拡張子::new("webp"), 素材Kind::画像),
    (ファイルの拡張子::new("tif"), 素材Kind::画像),
    (ファイルの拡張子::new("tiff"), 素材Kind::画像),
    (ファイルの拡張子::new("exr"), 素材Kind::画像),
    (ファイルの拡張子::new("hdr"), 素材Kind::画像),
    (ファイルの拡張子::new("ktx2"), 素材Kind::画像),
    (ファイルの拡張子::new("dds"), 素材Kind::画像),
    (ファイルの拡張子::new("ico"), 素材Kind::画像),
    (ファイルの拡張子::new("psd"), 素材Kind::画像),
    (ファイルの拡張子::new("mp4"), 素材Kind::動画),
    (ファイルの拡張子::new("webm"), 素材Kind::動画),
    (ファイルの拡張子::new("mov"), 素材Kind::動画),
    (ファイルの拡張子::new("mkv"), 素材Kind::動画),
    (ファイルの拡張子::new("avi"), 素材Kind::動画),
    (ファイルの拡張子::new("wav"), 素材Kind::音),
    (ファイルの拡張子::new("ogg"), 素材Kind::音),
    (ファイルの拡張子::new("mp3"), 素材Kind::音),
    (ファイルの拡張子::new("flac"), 素材Kind::音),
    (ファイルの拡張子::new("m4a"), 素材Kind::音),
    (ファイルの拡張子::new("opus"), 素材Kind::音),
    (ファイルの拡張子::new("aac"), 素材Kind::音),
    (ファイルの拡張子::new("aiff"), 素材Kind::音),
    (ファイルの拡張子::new("glb"), 素材Kind::モデル),
    (ファイルの拡張子::new("gltf"), 素材Kind::モデル),
    (ファイルの拡張子::new("bin"), 素材Kind::モデル),
    (ファイルの拡張子::new("fbx"), 素材Kind::モデル),
    (ファイルの拡張子::new("obj"), 素材Kind::モデル),
    (ファイルの拡張子::new("blend"), 素材Kind::モデル),
    (ファイルの拡張子::new("heightgrid"), 素材Kind::地形),
    (ファイルの拡張子::new("f32raw"), 素材Kind::地形),
    (ファイルの拡張子::new("ttf"), 素材Kind::フォント),
    (ファイルの拡張子::new("otf"), 素材Kind::フォント),
    (ファイルの拡張子::new("ttc"), 素材Kind::フォント),
    (ファイルの拡張子::new("woff"), 素材Kind::フォント),
    (ファイルの拡張子::new("woff2"), 素材Kind::フォント),
];

impl 素材Kind {
    /// @explain 表の拡張子と素材kindの組を、表の順に返す。新しいプロジェクトの `.gitattributes` が、表の各拡張子を1行にするために読む。
    pub fn iter拡張子と素材kindの組() -> impl Iterator<Item = (ファイルの拡張子, 素材Kind)> {
        拡張子と素材の対応表.iter().copied()
    }

    /// @explain ファイルの位置の最後の拡張子が表のどれかに当たれば、その素材Kind。大文字と小文字を区別しない。表に無ければ無い。
    pub fn find位置の素材kind(位置: &プロジェクトフォルダーの中のファイルの位置) -> Option<Self> {
        let 最後の拡張子 = 位置.find最後の拡張子の表記()?;
        拡張子と素材の対応表.iter().find(|(拡張子, _)| 拡張子.大文字と小文字を区別せず表記と同じか(&最後の拡張子)).map(|(_, 素材)| *素材)
    }
}
