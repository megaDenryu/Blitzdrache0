// @explain トレイト実装を別ファイルに分けたもの。外部の log::Record を受け取り、共有の書き手へ1行を渡す。
use crate::ログを出した場所def::受け取るログの場所の接頭辞;
use crate::{ログの1件, ログの書き手, ログの重要度, ログを出した場所};

impl log::Log for ログの書き手 {
    fn enabled(&self, メタデータ: &log::Metadata<'_>) -> bool {
        メタデータ.target().starts_with(受け取るログの場所の接頭辞) && ログの重要度::from外部の重要度(メタデータ.level()).is_some()
    }

    fn log(&self, 記録: &log::Record<'_>) {
        if self.enabled(記録.metadata())
            && let Some(重要度) = ログの重要度::from外部の重要度(記録.level())
        {
            let 出力元 = self.出力元.with場所(ログを出した場所::from文字列(記録.target()));
            self.writeログの1件(ログの1件::from内容(&出力元, 重要度, *記録.args()));
        }
    }

    fn flush(&self) {
        // @contract 各行は書き込むたびに flush 済みなので、プロセス内に未出力のバッファを持たない。
    }
}
