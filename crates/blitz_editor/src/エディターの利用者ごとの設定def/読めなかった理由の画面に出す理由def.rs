//! 設定のreadErrorとツールバーの構成のreadErrorの、画面に出す理由。保存したファイルを読めなかった理由を、利用者が取り除ける理由と次にすることで答える。OS とライブラリの文は詳しい内容(ログとコピー)に残す。
//! 入出力の失敗とバージョンの不一致と JSON の誤りの文は、それぞれの型の画面に出す理由か読み替えに任せ、ここに文を重ねない。

use blitz_editor_view::{画面に出す理由, 画面の文, 画面の理由};

use super::ツールバーの構成def::ツールバーの構成のreadError;
use super::設定のreadError;
use crate::誤りを画面の理由にするdef::誤りを画面の理由にする;

impl 設定のreadError {
    fn to画面の理由(&self) -> 画面の理由 {
        match self {
            Self::カメラの向きと距離の不正(_) => 画面の理由::new(画面の文::from定数("保存した設定の内容が正しくありません。"))
                .with次にすること(画面の文::from定数("設定のファイルが壊れていないか確認してください。バックアップがあれば、そのファイルを使ってください。"))
                .with詳しい内容(self.to_string()),
            Self::ファイルを読めなかった(理由) => 理由.to画面の理由().with詳しい内容(self.to_string()),
            Self::内容を読めなかった(理由) => 理由.to画面の理由().with詳しい内容(self.to_string()),
            Self::バージョン不一致(理由) => 画面の理由::from画面に出す理由(理由).with詳しい内容(self.to_string()),
        }
    }
}

impl 画面に出す理由 for 設定のreadError {
    fn 理由の文(&self) -> 画面の文 {
        self.to画面の理由().理由の文()
    }

    fn 次にすること(&self) -> Option<画面の文> {
        self.to画面の理由().次にすること()
    }
}

impl ツールバーの構成のreadError {
    fn to画面の理由(&self) -> 画面の理由 {
        match self {
            Self::ファイルを読めなかった(理由) => 理由.to画面の理由().with詳しい内容(self.to_string()),
            Self::内容を読めなかった(理由) => 理由.to画面の理由().with詳しい内容(self.to_string()),
            Self::バージョン不一致(理由) => 画面の理由::from画面に出す理由(理由).with詳しい内容(self.to_string()),
        }
    }
}

impl 画面に出す理由 for ツールバーの構成のreadError {
    fn 理由の文(&self) -> 画面の文 {
        self.to画面の理由().理由の文()
    }

    fn 次にすること(&self) -> Option<画面の文> {
        self.to画面の理由().次にすること()
    }
}
