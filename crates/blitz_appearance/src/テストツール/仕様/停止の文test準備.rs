//! @explain 停止を受ける見本を1つ動かし、停止しなかったときと停止の文が期待する文を含まないときに、名前付きの失敗の文を返す、仕様のテストの準備。

pub(crate) fn 停止の見本(名前: &str, 期待する文: &str, 操作: impl FnOnce()) -> Option<String> {
    let Err(エラー) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(操作)) else {
        return Some(format!("{名前}: 停止しなかった"));
    };
    let 文 = 停止の文(&*エラー);
    (!文.contains(期待する文)).then(|| format!("{名前}: 停止の文が期待と違う: {文}"))
}

fn 停止の文(エラー: &(dyn std::any::Any + Send)) -> String {
    match (エラー.downcast_ref::<&str>(), エラー.downcast_ref::<String>()) {
        (Some(文), _) => 文.to_string(),
        (None, Some(文)) => 文.clone(),
        (None, None) => "文字列でない停止".to_string(),
    }
}
