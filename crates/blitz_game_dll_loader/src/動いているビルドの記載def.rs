//! 照合に成功した3つの記載だけをプロセスに保持し、失敗後の読み込みでは計算をやり直す。

use crate::ビルドのファイルdef::ビルドのファイル;
use crate::ビルドの照合Error;
use blitz_dev_build_record::{ビルドの記録, ファイルの記載, 記録するファイルの役割Kind};
use blitz_file::絶対ファイルパス;
use std::sync::OnceLock;

static 動いているビルドの記載の一度きりの計算: OnceLock<動いているビルドの記載> = OnceLock::new();

pub(crate) struct 動いているビルドの記載 {
    記載list: [ファイルの記載; 3],
}

impl 動いているビルドの記載 {
    pub(crate) fn check記録(記録: &ビルドの記録, 実行ファイル: &絶対ファイルパス) -> Result<(), ビルドの照合Error> {
        if let Some(実際) = 動いているビルドの記載の一度きりの計算.get() {
            return 実際.check記載(記録);
        }
        let 実際 = Self::try_from記録(記録, 実行ファイル)?;
        実際.check記載(記録)?;
        let _ = 動いているビルドの記載の一度きりの計算.set(実際);
        Ok(())
    }

    fn try_from記録(記録: &ビルドの記録, 実行ファイル: &絶対ファイルパス) -> Result<Self, ビルドの照合Error> {
        use 記録するファイルの役割Kind::{エディターの実行ファイル, エンジンの共有DLL, 標準ライブラリのDLL};
        let try_read記載 = |役割| ビルドのファイル::from記録と役割(記録, 実行ファイル, 役割).try_read記載();
        Ok(Self {
            記載list: [try_read記載(エディターの実行ファイル)?, try_read記載(エンジンの共有DLL)?, try_read記載(標準ライブラリのDLL)?],
        })
    }

    fn check記載(&self, 記録: &ビルドの記録) -> Result<(), ビルドの照合Error> {
        self.記載list.iter().try_for_each(|実際| 記録.check実際のファイルとの一致(実際).map_err(|エラー| ビルドの照合Error::from不一致(実際, エラー)))
    }
}
