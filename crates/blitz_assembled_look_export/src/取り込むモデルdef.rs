//! 取り込むモデル: 部品か動物のモデルのファイル(glb)を読み、`blitz_gltf_import` の取り込みと同じ変換で、プレハブへ持ち込むコマンドにする。
//! 部品と動物のモデルは、バッファも画像もファイルの中にある1つの glb である前提で読む。外部のファイルを参照していれば、半端な見た目にしないため断る。

use blitz_file::絶対ファイルパス;
use blitz_gltf_import::{外部の参照の中身Map, 読んだglTF};
use blitz_prefab_editing_core::{プレハブ, プレハブCommand, ゲームオブジェクトの識別子, 兄弟の中の添字, 持ち込む先};

use crate::見た目のプレハブの書き出しError;

// Git LFS の参照の情報のファイルの先頭。実体を取ってきていないクローンでは、モデルのファイルがこの文字列で始まる。
const LFSの参照の先頭: &[u8] = b"version https://git-lfs";

/// 取り込むモデルとは、読んで壊れていないと分かったモデルのファイル1つと、その場所の組のことである。
pub struct 取り込むモデル {
    ファイル: 絶対ファイルパス,
    gltf: 読んだglTF,
}

impl 取り込むモデル {
    /// モデルのファイルを読む。実体を取ってきていないファイル・壊れたファイル・外部のファイルを参照するファイルは断る。
    pub fn try_readファイル(ファイル: &絶対ファイルパス) -> Result<Self, 見た目のプレハブの書き出しError> {
        let バイト列 = ファイル.try_readバイト列().map_err(|理由| 見た目のプレハブの書き出しError::モデルのファイルを読めない { ファイル: ファイル.clone(), 理由: 理由.to_string() })?;
        if バイト列.starts_with(LFSの参照の先頭) {
            return Err(見た目のプレハブの書き出しError::LFSの実体を取っていない { ファイル: ファイル.clone() });
        }
        let 取り込めない = |理由: String| 見た目のプレハブの書き出しError::モデルを取り込めない { ファイル: ファイル.clone(), 理由 };
        let gltf = 読んだglTF::try_parse(&バイト列).map_err(|理由| 取り込めない(理由.to_string()))?;
        let 参照list = gltf.try_外部の参照list().map_err(|理由| 取り込めない(理由.to_string()))?;
        if let Some(参照) = 参照list.first() {
            return Err(見た目のプレハブの書き出しError::モデルのファイルが外部の参照を持つ { ファイル: ファイル.clone(), 参照の表記: 参照.参照の表記().to_owned() });
        }
        Ok(Self { ファイル: ファイル.clone(), gltf })
    }

    /// 親の子の列の位置へ、モデルの木を持ち込むコマンドを組む。コマンドを組むのは、持ち込む先のプレハブが次に発行する識別子を読むためである。
    pub fn try_持ち込むコマンドを組む(&self, プレハブ: &プレハブ, 親: ゲームオブジェクトの識別子, 位置: 兄弟の中の添字, 根の名前: &str) -> Result<プレハブCommand, 見た目のプレハブの書き出しError> {
        let 先 = 持ち込む先::from親と位置(親, 位置);
        let 結果 = self
            .gltf
            .try_コマンドを組む(&外部の参照の中身Map::default(), プレハブ, 先, 根の名前)
            .map_err(|理由| 見た目のプレハブの書き出しError::モデルを取り込めない { ファイル: self.ファイル.clone(), 理由: 理由.to_string() })?;
        Ok(結果.コマンド().clone())
    }
}
