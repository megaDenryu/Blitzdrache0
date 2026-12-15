//! 誤りを画面の理由にするの、`blitz_game_catalog` の誤りの型の読み替え。目録のファイルを目録として読めなかった理由を、形式のバージョンの食い違いと、壊れていることに分け、次にすることは目録を書き出し直す手に絞る。目録のファイルの場所と JSON の行と列は、詳しい内容(ログとコピー)に残す。

use blitz_editor_view::{画面の文, 画面の理由};
use blitz_game_catalog::{目録のファイルのJSONのparseError, 目録のファイルのparseError, 目録のファイルの内容破損Error};

use super::誤りを画面の理由にする;

const 書き出し直す手: &str = "ゲームをビルドして目録を書き出し直し、「目録を読み直す」を押してください。";

fn 壊れている理由(詳しい内容: String) -> 画面の理由 {
    画面の理由::new(画面の文::from定数("ゲームの目録のファイルが壊れていて、目録として読めません。"))
        .with次にすること(画面の文::from定数(書き出し直す手))
        .with詳しい内容(詳しい内容)
}

impl 誤りを画面の理由にする for 目録のファイルのparseError {
    fn to画面の理由(&self) -> 画面の理由 {
        match self {
            Self::形式のバージョンが合わない { .. } => 画面の理由::new(画面の文::from定数("ゲームの目録のファイルの形式が、このエディターの読む形式と合いません。"))
                .with次にすること(画面の文::from定数(書き出し直す手))
                .with詳しい内容(self.to_string()),
            Self::壊れている(理由) => 理由.to画面の理由().with詳しい内容(self.to_string()),
        }
    }
}

impl 誤りを画面の理由にする for 目録のファイルの内容破損Error {
    fn to画面の理由(&self) -> 画面の理由 {
        壊れている理由(self.to_string())
    }
}

impl 誤りを画面の理由にする for 目録のファイルのJSONのparseError {
    fn to画面の理由(&self) -> 画面の理由 {
        壊れている理由(self.to_string())
    }
}
