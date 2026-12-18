use std::sync::Arc;

use blitz_log::{エディターのログのパス, プロセス番号, ログの出力元, ログの書き手, ログを出した場所, 協定世界時からの時差};

// @contract 引数の読み取りとOSへの問い合わせより先に、ファイルに触らない書き手をフックへ渡す。
pub(crate) fn ログの書き手を作ってフックと受け手を登録する() -> Arc<ログの書き手> {
    let ログ = Arc::new(ログの書き手::new(
        std::time::SystemTime::now(),
        プロセス番号::from_osの値(std::process::id()),
        ログの出力元::new(ログを出した場所::from文字列(module_path!()), std::time::SystemTime::now, 協定世界時からの時差::from_osの地域の設定),
        エディターのログのパス::try_osの利用者の状態保存先から組み立てる,
    ));
    let panic用 = Arc::clone(&ログ);
    let 前のフック = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |内容| {
        panic用.write_panicの1件(内容);
        前のフック(内容);
    }));
    if let Err(理由) = log::set_boxed_logger(Box::new(Arc::clone(&ログ))) {
        log::Log::log(&*ログ, &log::Record::builder().level(log::Level::Warn).target(module_path!()).args(format_args!("ログの受け手を登録できなかった: {理由}")).build());
    } else {
        log::set_max_level(log::LevelFilter::Info);
    }
    ログ
}
