//! 動いている3つのファイルの内容をプロセスにつき1回だけ計算し、記録の変更後も実際の値を保つ。

use crate::ビルドの照合Error;
use blitz_dev_build_record::{ビルドの記録, ファイルの記載, 内容の識別値, 記録するファイルの役割Kind};
use blitz_file::{ファイル名, 相対ディレクトリパス, 絶対ディレクトリパス, 絶対ファイルパス};
use std::sync::OnceLock;

static 動いているファイル: OnceLock<Result<動いているビルドの記載, ビルドの照合Error>> = OnceLock::new();

pub(crate) struct 動いているビルドの記載 {
    記載list: [ファイルの記載; 3],
}

impl 動いているビルドの記載 {
    pub(crate) fn check記録(記録: &ビルドの記録, 実行ファイル: &絶対ファイルパス) -> Result<(), ビルドの照合Error> {
        let 実際 = 動いているファイル.get_or_init(|| Self::try_from記録(記録, 実行ファイル)).as_ref().map_err(Clone::clone)?;
        実際.記載list.iter().try_for_each(|記載| check記載(記録, 記載))
    }

    fn try_from記録(記録: &ビルドの記録, 実行ファイル: &絶対ファイルパス) -> Result<Self, ビルドの照合Error> {
        use 記録するファイルの役割Kind::{エディターの実行ファイル, エンジンの共有DLL, 標準ライブラリのDLL};
        let 置き場 = 実行ファイル.親のディレクトリ();
        let 名前 = ファイル名::try_new(実行ファイル.名前の表記()).map_err(|理由| ビルドの照合Error::実行ファイルの場所 { 理由: 理由.to_string() })?;
        let エディター = try_read記載(エディターの実行ファイル, 名前, 実行ファイル)?;
        let try_read隣のファイル = |役割| {
            let 名前 = 記録.記載(役割).ファイル名().clone();
            try_read記載(役割, 名前.clone(), &置き場のファイル(&置き場, 名前))
        };
        Ok(Self {
            記載list: [エディター, try_read隣のファイル(エンジンの共有DLL)?, try_read隣のファイル(標準ライブラリのDLL)?],
        })
    }
}

pub(crate) fn 置き場のファイル(置き場: &絶対ディレクトリパス, 名前: ファイル名) -> 絶対ファイルパス {
    置き場.相対ファイルパスを繋ぐ(&相対ディレクトリパス::根().ファイル(名前))
}

pub(crate) fn check記載(記録: &ビルドの記録, 実際: &ファイルの記載) -> Result<(), ビルドの照合Error> {
    記録.check実際のファイルとの一致(実際).map_err(|理由| ビルドの照合Error::不一致 {
        役割: 実際.役割(),
        ファイル: 実際.ファイル名().to_string(),
        理由: 理由.to_string(),
    })
}

fn try_read記載(役割: 記録するファイルの役割Kind, 名前: ファイル名, パス: &絶対ファイルパス) -> Result<ファイルの記載, ビルドの照合Error> {
    let 識別値 = 内容の識別値::try_fromファイル(パス).map_err(|理由| ビルドの照合Error::ファイルのread {
        役割,
        ファイル: パス.to_string(),
        理由: 理由.to_string(),
    })?;
    Ok(ファイルの記載::new(役割, 名前, 識別値))
}
