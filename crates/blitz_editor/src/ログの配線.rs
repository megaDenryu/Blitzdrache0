use std::sync::Arc;

use blitz_log::{エディターのログのパス, ログの書き手, ログの起動Kind};

use crate::エディターの起動の仕方def::エディターの起動の仕方;
use crate::起動の指定def::起動の指定;

// 引数の読み取りとOSへの問い合わせより先に、ファイルに触らない書き手をフックへ渡す。
pub(crate) fn panicフックを登録する() -> Arc<ログの書き手> {
    let ログ = Arc::new(ログの書き手::new());
    let panic用 = Arc::clone(&ログ);
    let 前のフック = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |内容| {
        panic用.panicを書き込む(内容);
        前のフック(内容);
    }));
    ログ.保存先を渡す(エディターのログのパス::try_osの利用者の状態の置き場から組み立てる());
    if let Err(理由) = log::set_boxed_logger(Box::new(Arc::clone(&ログ))) {
        log::Log::log(&*ログ, &log::Record::builder().level(log::Level::Warn).target("blitz_editor").args(format_args!("ログの受け手を登録できなかった: {理由}")).build());
    } else {
        log::set_max_level(log::LevelFilter::Info);
    }
    ログ
}

// ウィンドウの起動は、エディターの動作Kind::from起動の指定と同じ指定を分類する。引数の文字列や個数では判定しない。
pub(crate) fn ログの起動の種類(仕方: &エディターの起動の仕方) -> ログの起動Kind {
    match 仕方 {
        エディターの起動の仕方::画面なしで動かす(_) => ログの起動Kind::画面なし,
        エディターの起動の仕方::ウィンドウを開く(指定) => match 指定 {
            起動の指定::編集する => ログの起動Kind::編集,
            起動の指定::画面を自動テストする(_, _) => ログの起動Kind::画面の自動テスト,
            起動の指定::シーンビュー4つのGPU時間を計測する(_, _) => ログの起動Kind::GPU時間の計測,
        },
    }
}
