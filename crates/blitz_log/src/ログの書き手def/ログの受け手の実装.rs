// トレイト実装を別ファイルに分けたもの。外部の log::Record を受け取り、共有の書き手へ1行を渡す。
use crate::ログを出した場所def::受け取るログの場所の接頭辞;
use crate::{ログの1件, ログの書き手, ログの重要度, ログを出した場所};

impl log::Log for ログの書き手 {
    fn enabled(&self, 情報: &log::Metadata<'_>) -> bool {
        情報.target().starts_with(受け取るログの場所の接頭辞) && ログの重要度::from外部の重さ(情報.level()).is_some()
    }

    fn log(&self, 内容: &log::Record<'_>) {
        if self.enabled(内容.metadata())
            && let Some(重さ) = ログの重要度::from外部の重さ(内容.level())
        {
            let 出力元 = self.出力元.with場所(ログを出した場所::from文字列(内容.target()));
            self.writeログの1件(ログの1件::from内容(&出力元, 重さ, *内容.args()));
        }
    }

    fn flush(&self) {
        // 各行は書き込むたびに flush 済みなので、プロセス内に未出力のバッファを持たない。
    }
}
