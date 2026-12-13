//! プレハブを実行時形式で書き、カタログと生成台帳に登録する。

use blitz_engine::{try_プレハブを実行時形式へ格納する, アセットメタデータ};

use super::super::台帳への記録kind::台帳への記録Kind;
use super::実行時アセットのコンパイル;
use crate::{実行時アセットのコンパイルError, 生成台帳};

impl 実行時アセットのコンパイル {
    pub(super) fn try_プレハブを書いて登録する(&mut self, 台帳: &mut 生成台帳) -> Result<(), 実行時アセットのコンパイルError> {
        for (表記, プレハブ) in std::mem::take(&mut self.プレハブlist) {
            let 安定id = 表記.toアセットid();
            let バイト列 = try_プレハブを実行時形式へ格納する(&プレハブ).map_err(|原因| {
                実行時アセットのコンパイルError::ソース不正(format!("プレハブ {} を実行時形式へ格納できなかった。{原因}", 表記.as_str()))
            })?;
            self.出力.try_アセットを書いてカタログへ載せる(安定id, &バイト列, Vec::new(), アセットメタデータ::default(), 台帳への記録Kind::記録する(台帳))?;
        }
        Ok(())
    }
}
