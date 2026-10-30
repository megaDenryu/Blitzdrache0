// トレイト実装の分離。外部のlog::Recordを受け取り、共有の書き手へ1行を渡す。
use crate::ログの行::formatログの行;
use crate::{ログの書き手, ログの重さ};

impl log::Log for ログの書き手 {
    fn enabled(&self, 情報: &log::Metadata<'_>) -> bool {
        ログの重さ::from外部の重さ(情報.level()).is_some()
    }

    fn log(&self, 内容: &log::Record<'_>) {
        if let Some(重さ) = ログの重さ::from外部の重さ(内容.level()) {
            self.行を書く(&formatログの行(重さ, 内容.target(), *内容.args()));
        }
    }

    fn flush(&self) {
        // 各行は書くたびにflush済みであり、プロセス内に未確定の出力を持たない。
    }
}
