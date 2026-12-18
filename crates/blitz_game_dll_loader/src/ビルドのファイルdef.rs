//! @explain 記録の役割に対応するファイルの絶対パスを持ち、実際のファイル名と内容の識別値を読んで記録と照合する。

use crate::ビルドの照合Error;
use blitz_dev_build_record::{ビルドの記録, ファイルの記載, 内容の識別値, 記録されるファイルの役割Kind};
use blitz_file::{ファイル名, 相対ディレクトリパス, 絶対ファイルパス};

pub(crate) struct ビルドのファイル {
    役割: 記録されるファイルの役割Kind,
    パス: 絶対ファイルパス,
}

impl ビルドのファイル {
    pub(crate) fn from記録と役割(記録: &ビルドの記録, 実行ファイル: &絶対ファイルパス, 役割: 記録されるファイルの役割Kind) -> Self {
        let パス = match 役割 {
            記録されるファイルの役割Kind::エディターの実行ファイル | 記録されるファイルの役割Kind::開発用のエディターの実行ファイル => 実行ファイル.clone(),
            記録されるファイルの役割Kind::エンジンの共有DLL | 記録されるファイルの役割Kind::標準ライブラリのDLL | 記録されるファイルの役割Kind::ゲームのDLL => {
                let 名前 = 記録.記載(役割).ファイル名().clone();
                実行ファイル.親のディレクトリ().相対ファイルパスを繋ぐ(&相対ディレクトリパス::根().ファイル(名前))
            }
        };
        Self { 役割, パス }
    }

    pub(crate) fn パス(&self) -> &絶対ファイルパス {
        &self.パス
    }

    pub(crate) fn try_read記載(&self) -> Result<ファイルの記載, ビルドの照合Error> {
        let 識別値 = 内容の識別値::try_fromファイル(&self.パス).map_err(|エラー| self.to_readのエラー(エラー))?;
        self.try_calc記載(識別値)
    }

    pub(crate) fn check記載(&self, 記録: &ビルドの記録, 識別値: 内容の識別値) -> Result<(), ビルドの照合Error> {
        let 実際 = self.try_calc記載(識別値)?;
        記録.check実際のファイルとの一致(&実際).map_err(ビルドの照合Error::不一致)
    }

    pub(crate) fn to_readのエラー(&self, エラー: impl std::fmt::Display) -> ビルドの照合Error {
        ビルドの照合Error::fromファイルのreadのエラー(self.役割, &self.パス, エラー)
    }

    fn try_calc記載(&self, 識別値: 内容の識別値) -> Result<ファイルの記載, ビルドの照合Error> {
        let 名前 = ファイル名::try_new(self.パス.名前の表記()).map_err(|エラー| self.to_readのエラー(エラー))?;
        Ok(ファイルの記載::new(self.役割, 名前, 識別値))
    }
}
