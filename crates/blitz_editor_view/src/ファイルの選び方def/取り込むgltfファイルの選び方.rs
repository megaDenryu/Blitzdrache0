//! 取り込む glTF ファイルの選び方は、ファイルの選び方を受けて、読み込んだ値・失敗の理由・キャンセルのいずれかを返す独立した工程である。

use std::io;

use blitz_editor_core::絶対ファイルパス;
use rfd::FileDialog;

use super::ファイルの選び方;
use crate::{取り込むglTFファイルの読み込みResult, 読み込んだglTFファイル};

impl ファイルの選び方 {
    /// .glb と .gltf に絞って1つのファイルを選ばせて読む。キャンセルしたときと、決め打ちの答えを使う起動では選ばなかったことを返す。
    pub fn 取り込むgltfファイルを選んで読む(&self) -> 取り込むglTFファイルの読み込みResult {
        let 選んだファイル = match self {
            Self::OS標準の画面で選ぶ => FileDialog::new()
                .add_filter("glTF", &["glb", "gltf"])
                .set_title("取り込む glTF ファイルを選ぶ")
                .pick_file(),
            Self::ダイアログへの決め打ちの答えを使う(_) => None,
        };
        let Some(選んだファイル) = 選んだファイル else {
            return 取り込むglTFファイルの読み込みResult::選ばなかった;
        };
        let 読み込み = 絶対ファイルパス::try_fromダイアログで選ばれたもの(選んだファイル)
            .map_err(|理由| io::Error::new(io::ErrorKind::InvalidInput, 理由))
            .and_then(|ファイル| ファイル.try_readバイト列().map(|バイト列| 読み込んだglTFファイル::fromファイルのパスとバイト列(&ファイル, バイト列)));
        match 読み込み {
            Ok(ファイル) => 取り込むglTFファイルの読み込みResult::読み込んだ(ファイル),
            Err(理由) => 取り込むglTFファイルの読み込みResult::読めなかった(理由),
        }
    }
}
