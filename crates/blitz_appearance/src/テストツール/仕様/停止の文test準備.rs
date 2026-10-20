//! 停止を受ける見本を1つ動かし、停止しなかったときと停止の文が期待する文を含まないときに、名前付きの失敗の文を返す、仕様のテストの準備。

pub(crate) fn 停止の見本(名前: &str, 期待する文: &str, 操作: impl FnOnce()) -> Option<String> {
    let Err(誤り) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(操作)) else {
        return Some(format!("{名前}: 停止しなかった"));
    };
    let 文 = 停止の文(&*誤り);
    (!文.contains(期待する文)).then(|| format!("{名前}: 停止の文が期待と違う: {文}"))
}

fn 停止の文(誤り: &(dyn std::any::Any + Send)) -> String {
    match (誤り.downcast_ref::<&str>(), 誤り.downcast_ref::<String>()) {
        (Some(文), _) => 文.to_string(),
        (None, Some(文)) => 文.clone(),
        (None, None) => "文字列でない停止".to_string(),
    }
}
