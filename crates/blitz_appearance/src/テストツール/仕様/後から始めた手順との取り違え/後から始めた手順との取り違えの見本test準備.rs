//! 停止の見本を1つ動かし、停止しなかったときと停止の文が期待と違うときに、名前付きの失敗の文を返す。

const 後から始めた手順の文: &str = "描画の手順は、同じ天空の見え方で最後に始めた手順でなければならない";

pub(super) fn 停止の見本(名前: &str, 操作: impl FnOnce()) -> Option<String> {
    let Err(誤り) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(操作)) else {
        return Some(format!("{名前}: 停止しなかった"));
    };
    let 文 = 停止の文(&*誤り);
    (!文.contains(後から始めた手順の文)).then(|| format!("{名前}: 停止の文が期待と違う: {文}"))
}

fn 停止の文(誤り: &(dyn std::any::Any + Send)) -> String {
    match (誤り.downcast_ref::<&str>(), 誤り.downcast_ref::<String>()) {
        (Some(文), _) => 文.to_string(),
        (None, Some(文)) => 文.clone(),
        (None, None) => "文字列でない停止".to_string(),
    }
}
