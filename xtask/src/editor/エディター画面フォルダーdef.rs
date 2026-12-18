//! @explain @see @contract ブラウザ側のエディター画面(`editor_web`)が住むフォルダー。担当するのは、このフォルダーに何が在るか
//! (viteの設定・依存の導入先)と、ここで開発サーバーをどう起動するかである。
//! フォルダーの中の名前はリポジトリの中のパスの宣言(`xtask/src/リポジトリのパス/リポジトリの中のパスの宣言.rs`)が持ち、この型は宣言から組み立てた絶対パスだけを受け取る。

use std::process::Command;

use blitz_file::絶対ファイルパス;

use super::子プロセスの木def::子プロセスの木;
use crate::リポジトリのパス::エディター画面のパッケージのパス;

pub(crate) struct エディター画面フォルダー {
    パッケージ: エディター画面のパッケージのパス,
}

impl エディター画面フォルダー {
    pub(crate) fn from宣言したパッケージ(パッケージ: エディター画面のパッケージのパス) -> Self {
        Self { パッケージ }
    }

    /// @explain viteの設定ファイル。開発サーバーの待ち受け口の番号の正本がここに在る。
    pub(crate) fn vite設定のパス(&self) -> &絶対ファイルパス {
        self.パッケージ.vite設定()
    }

    /// @purpose 依存の導入が済んでいなければ開発サーバーは起動できないため、起動を試みる前に見る。
    fn 依存の導入が済んでいるか(&self) -> bool {
        self.パッケージ.依存の導入先().このディレクトリ().在るか()
    }

    pub(crate) fn 開発サーバーの起動を試みる(&self) -> Option<子プロセスの木> {
        if !self.依存の導入が済んでいるか() {
            println!("editor_web/node_modules が無い。次を実行してから改めて `cargo xtask editor` を起動する: (cd editor_web && npm install)");
            println!("編集サーバーだけを起動して続ける。");
            return None;
        }
        match Command::new(crate::ブラウザ側の取り揃え::ブラウザ側def::npmのプログラム名())
            .args(["run", "dev"])
            .current_dir(self.パッケージ.このディレクトリ().外部の道具へ渡すパス())
            .spawn()
        {
            Ok(子) => Some(子プロセスの木::from起動済みの子(子)),
            Err(原因) => {
                println!("editor_webの開発サーバーを起動できない: {原因}");
                println!("Node.jsとnpmを導入したうえで、editor_webで `npm run dev` を手で実行する。");
                None
            }
        }
    }
}
