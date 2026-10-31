//! 照合したファイルを、Library の読み込みが終わるまで書き換えも削除もできない形で保つ。

use crate::ビルドの照合Error;
use crate::動いているビルドの記載def::{check記載, 動いているビルドの記載, 置き場のファイル};
use blitz_dev_build_record::{ビルドの記録のファイル, ファイルの記載, 内容の識別値, 記録するファイルの役割Kind};
use blitz_file::絶対ファイルパス;
use std::fs::{File, OpenOptions};
#[cfg(windows)]
use std::os::windows::fs::OpenOptionsExt;

pub(crate) struct 照合済みのゲームDLL {
    パス: 絶対ファイルパス,
    _手: File,
}

impl 照合済みのゲームDLL {
    pub(crate) fn try_new() -> Result<Self, ビルドの照合Error> {
        if !cfg!(windows) {
            return Err(ビルドの照合Error::未対応のOS);
        }
        let 実行ファイル = std::env::current_exe().map_err(|理由| ビルドの照合Error::実行ファイルの場所 { 理由: 理由.to_string() })?;
        let 実行ファイル = 絶対ファイルパス::try_from起動引数(実行ファイル).map_err(|理由| ビルドの照合Error::実行ファイルの場所 { 理由: 理由.to_string() })?;
        let 置き場 = 実行ファイル.親のディレクトリ();
        let 記録 = ビルドの記録のファイル::from置き場(&置き場).try_readビルドの記録().map_err(|理由| ビルドの照合Error::記録 { 理由: 理由.to_string() })?;
        動いているビルドの記載::check記録(&記録, &実行ファイル)?;
        let 役割 = 記録するファイルの役割Kind::ゲームのDLL;
        let 名前 = 記録.記載(役割).ファイル名().clone();
        let パス = 置き場のファイル(&置き場, 名前.clone());
        let readの誤り = |理由: std::io::Error| ビルドの照合Error::ファイルのread {
            役割,
            ファイル: パス.to_string(),
            理由: 理由.to_string(),
        };
        let mut 開き方 = OpenOptions::new();
        開き方.read(true);
        // FILE_SHARE_READ だけを認め、別の手からの書き換えと削除による置換を拒む。
        #[cfg(windows)]
        開き方.share_mode(1);
        let mut 手 = 開き方.open(パス.外部の道具へ渡すパス()).map_err(readの誤り)?;
        let 識別値 = 内容の識別値::try_from読み手(&mut 手).map_err(readの誤り)?;
        check記載(&記録, &ファイルの記載::new(役割, 名前, 識別値))?;
        Ok(Self { パス, _手: 手 })
    }

    pub(crate) fn パス(&self) -> &絶対ファイルパス {
        &self.パス
    }
}
