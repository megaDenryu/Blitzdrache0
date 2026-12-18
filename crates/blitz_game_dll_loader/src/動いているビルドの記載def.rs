//! @explain 照合に成功した3つの記載だけをプロセスに保持し、失敗後の読み込みでは計算をやり直す。
//! 動いている実行ファイルは、本体のエディターか開発用のエディターのどちらかであり、実行ファイルの名前をもとにビルドの記録から該当する役割を判定して照らし合わせる。

use crate::ビルドのファイルdef::ビルドのファイル;
use crate::ビルドの照合Error;
use blitz_dev_build_record::{ビルドの記録, ファイルの記載, 記録されるファイルの役割Kind};
use blitz_file::絶対ファイルパス;
use std::sync::OnceLock;

static 照合に成功した動いているビルドの記載: OnceLock<動いているビルドの記載> = OnceLock::new();

pub(crate) struct 動いているビルドの記載 {
    記載list: [ファイルの記載; 3],
}

impl 動いているビルドの記載 {
    pub(crate) fn check記録(記録: &ビルドの記録, 実行ファイル: &絶対ファイルパス) -> Result<(), ビルドの照合Error> {
        if let Some(実際) = 照合に成功した動いているビルドの記載.get() {
            return 実際.check記載(記録);
        }
        let 実際 = Self::try_from記録(記録, 実行ファイル)?;
        実際.check記載(記録)?;
        let _ = 照合に成功した動いているビルドの記載.set(実際);
        Ok(())
    }

    fn try_from記録(記録: &ビルドの記録, 実行ファイル: &絶対ファイルパス) -> Result<Self, ビルドの照合Error> {
        use 記録されるファイルの役割Kind::{エディターの実行ファイル, エンジンの共有DLL, 標準ライブラリのDLL};
        // @explain パスからファイル名を取り出せない実行ファイルは、ひとまず本体の役割として読み、記載を作るところで読めない理由を返す。
        let 実行ファイルの役割 = 実行ファイル.try_toファイル名().map_or(エディターの実行ファイル, |名前| 記録.動いている実行ファイルの役割を判定する(&名前));
        let try_read記載 = |役割| ビルドのファイル::from記録と役割(記録, 実行ファイル, 役割).try_read記載();
        Ok(Self {
            記載list: [try_read記載(実行ファイルの役割)?, try_read記載(エンジンの共有DLL)?, try_read記載(標準ライブラリのDLL)?],
        })
    }

    fn check記載(&self, 記録: &ビルドの記録) -> Result<(), ビルドの照合Error> {
        self.記載list.iter().try_for_each(|実際| 記録.check実際のファイルとの一致(実際).map_err(ビルドの照合Error::不一致))
    }
}
