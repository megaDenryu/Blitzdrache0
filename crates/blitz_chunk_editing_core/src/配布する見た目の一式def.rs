//! @proof @explain @contract 配布を組むときに作る、検査値付きの容れ物。既存のプレハブの保存形式は変えない。
//! 先頭は拡張子の付かない見分ける名前(定義は識別子の表記、部品は部品の名前。画面の呼び名でない)の改行区切り。名前と同じ順にプレハブの保存内容を1塊ずつ持つ。

#[path = "配布する見た目の一式def/一式の照合def.rs"]
mod 一式の照合def;
#[path = "配布する見た目の一式def/見た目の書き出し先def.rs"]
mod 見た目の書き出し先def;
#[path = "配布する見た目の一式def/配布する見た目のread_error.rs"]
mod 配布する見た目のread_error;

use blitz_editor_core::{
    プロジェクトフォルダーからの相対パス, リリースバージョンの番号, 保存できるファイル, 保存の内容, 先頭データと塊の列, 塊の識別子の発行元, 容れ物の固定の識別値, 容れ物の見出し, 絶対ディレクトリパス, 絶対ファイルパス,
    読み書きする保存の形のバージョン, 識別子の付いた塊, 開発バージョンの番号,
};
use blitz_prefab_editing_core::プレハブ;
use 一式の照合def::一式の照合;
pub use 見た目の書き出し先def::見た目の書き出し先;
pub use 配布する見た目のread_error::配布する見た目のreadError;

const 見出し: 容れ物の見出し = 容れ物の見出し::from固定の識別値とバージョン(
    容れ物の固定の識別値::from8バイト(*b"BLTZLOOK"),
    読み書きする保存の形のバージョン::fromリリースバージョンと開発バージョン(リリースバージョンの番号::from番号(0), 開発バージョンの番号::from番号(2)),
);

blitz_editor_core::パスの木! {
    pub(crate) 配布の場所 {
        一式: ファイル = ("editor_looks.blitzpack"),
    }
}

/// @proof 配布する見た目の一式とは、棚の全定義と部品がそろっていることを確かめた雛形のファイルの集まりのことである。
#[derive(Debug, Clone)]
pub struct 配布する見た目の一式 {
    ファイルlist: Vec<(プロジェクトフォルダーからの相対パス, 保存の内容)>,
}
impl blitz_design::M不変Data for 配布する見た目の一式 {}

impl 配布する見た目の一式 {
    /// @explain 実行ファイルと並べる配布データの位置。
    pub fn ファイル(フォルダー: &絶対ディレクトリパス) -> 絶対ファイルパス {
        配布の場所::ルートから組み立てる(フォルダー.clone()).一式().clone()
    }

    /// @contract 配布の組み立てで呼ぶ。読み手と同じ確認を通ったバイト列だけを渡す。
    pub fn try_組む<'a>(見た目: impl IntoIterator<Item = (&'a str, &'a プレハブ)>) -> Result<Vec<u8>, 配布する見た目のreadError> {
        let mut 発行元 = 塊の識別子の発行元::default();
        let mut 名前list = Vec::new();
        let mut 塊list = Vec::new();
        for (名前, プレハブ) in 見た目 {
            名前list.push(名前);
            塊list.push(識別子の付いた塊::from識別子とバイト列(発行元.次の識別子を発行する(), プレハブ.to保存の内容().intoバイト列()));
        }
        let 列 = 先頭データと塊の列::from先頭データと塊list(名前list.join("\n").into_bytes(), 塊list);
        let バイト列 = 列.to容れ物のバイト列(&見出し);
        Self::try_fromバイト列(&バイト列)?;
        Ok(バイト列)
    }

    /// @contract 新しく作るときに読む。定義が欠ける・参照先が足りない・名前が重なるものは全体を拒む。
    pub fn try_fromバイト列(バイト列: &[u8]) -> Result<Self, 配布する見た目のreadError> {
        let 容れ物 = 先頭データと塊の列::try_parse容れ物のバイト列(バイト列, &見出し)?;
        let 列 = 容れ物.先頭データと塊の列();
        let 名前list = std::str::from_utf8(列.先頭データ())?.split('\n').collect::<Vec<_>>();
        if 名前list.len() != 列.塊list().len() {
            return Err(配布する見た目のreadError::一式の不一致);
        }
        let mut 照合 = 一式の照合::default();
        let mut ファイルlist = Vec::new();
        for (名前, 塊) in 名前list.into_iter().zip(列.塊list()) {
            let 内容 = 保存の内容::new(塊.バイト列().to_vec());
            let プレハブ = プレハブ::try_from保存の内容(&内容)?;
            let 相対パス = 照合.try_照合する(名前, &プレハブ)?.try_新しく書く場所(名前)?;
            照合.check場所の重なり(&相対パス.to斜線で区切った表記())?;
            ファイルlist.push((相対パス, 内容));
        }
        照合.check過不足()?;
        Ok(Self { ファイルlist })
    }

    /// @purpose 既存のファイルを置き換えずに写すため、プロジェクト内の位置と保存内容の組にする。
    pub fn intoファイルlist(self) -> Vec<(プロジェクトフォルダーからの相対パス, 保存の内容)> {
        self.ファイルlist
    }
}
