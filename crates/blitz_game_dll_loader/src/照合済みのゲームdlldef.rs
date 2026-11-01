//! 照合したファイルを、Library の読み込みが終わるまで書き換えも削除もできない形で保つ。
//! 実行ファイルと置き場はエディターのコンポジションルートが組んで渡す。このモジュールはパスを組み立てない。

use crate::ビルドのファイルdef::ビルドのファイル;
use crate::ビルドの照合Error;
use crate::ビルドの記録の識別def::ビルドの記録の識別;
use crate::動いているビルドの記載def::動いているビルドの記載;
use blitz_dev_build_record::{ビルドの記録のファイル, 内容の識別値, 記録されるファイルの役割Kind, 開発中のビルド置き場のパス};
use blitz_file::絶対ファイルパス;
use std::fs::{File, OpenOptions};
#[cfg(windows)]
use std::os::windows::fs::OpenOptionsExt;

pub(crate) struct 照合済みのゲームDLL {
    パス: 絶対ファイルパス,
    記録の識別: ビルドの記録の識別, // 照合に使った置き場のビルドの記録
    _開いたファイル: File,
}

impl 照合済みのゲームDLL {
    /// 置き場は、動いているエディターの実行ファイルのディレクトリから組んだものに限る。ほかのディレクトリを渡されたら、記録を読まずに断る。
    pub(crate) fn try_new(実行ファイル: &絶対ファイルパス, 置き場: &開発中のビルド置き場のパス) -> Result<Self, ビルドの照合Error> {
        if !cfg!(windows) {
            return Err(ビルドの照合Error::未対応のOS);
        }
        if 置き場.このディレクトリ() != &実行ファイル.親のディレクトリ() {
            return Err(ビルドの照合Error::from実行ファイルの隣でない置き場(実行ファイル, 置き場));
        }
        let 記録 = ビルドの記録のファイル::from置き場(置き場).try_readビルドの記録().map_err(ビルドの照合Error::from記録の読み込みのエラー)?;
        動いているビルドの記載::check記録(&記録, 実行ファイル)?;
        let ファイル = ビルドのファイル::from記録と役割(&記録, 実行ファイル, 記録されるファイルの役割Kind::ゲームのDLL);
        let mut 開き方 = OpenOptions::new();
        開き方.read(true);
        // FILE_SHARE_READ だけを認め、別の手からの書き換えと削除による置換を拒む。
        #[cfg(windows)]
        開き方.share_mode(1);
        let mut 開いたファイル = 開き方.open(ファイル.パス().外部の道具へ渡すパス()).map_err(|エラー| ファイル.to_readのエラー(エラー))?;
        let 識別値 = 内容の識別値::try_from読み手(&mut 開いたファイル).map_err(|エラー| ファイル.to_readのエラー(エラー))?;
        ファイル.check記載(&記録, 識別値)?;
        Ok(Self {
            パス: ファイル.パス().clone(),
            記録の識別: ビルドの記録の識別::from記録(記録),
            _開いたファイル: 開いたファイル,
        })
    }

    pub(crate) fn パス(&self) -> &絶対ファイルパス {
        &self.パス
    }

    pub(crate) fn 記録の識別(&self) -> &ビルドの記録の識別 {
        &self.記録の識別
    }
}
