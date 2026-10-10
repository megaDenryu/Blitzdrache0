//! 計測引数の生の値を、正値・有限値・大規模世界のシーンという制約へ通す。

pub(super) fn try_正の数を読む<T: std::str::FromStr + Default + PartialOrd>(名前: &str, 値: &str) -> Result<T, String> {
    let 数 = 値.parse::<T>().map_err(|_| 数が読めない誤り文を組み立てる(名前, 値))?;
    (数 > T::default()).then_some(数).ok_or_else(|| format!("{名前}は1以上でなければならない"))
}

pub(super) fn try_有限値を読む(名前: &str, 値: &str) -> Result<f64, String> {
    let 数 = 値.parse::<f64>().map_err(|_| 数が読めない誤り文を組み立てる(名前, 値))?;
    数.is_finite().then_some(数).ok_or_else(|| format!("{名前}は有限値でなければならない"))
}

pub(super) fn try_正の有限値を読む(名前: &str, 値: &str) -> Result<f64, String> {
    let 数 = try_有限値を読む(名前, 値)?;
    (数 > 0.0).then_some(数).ok_or_else(|| format!("{名前}は正でなければならない"))
}

pub(super) fn try_シーンを読む(値: &str) -> Result<crate::acceptance::検収シーン名, String> {
    (値 == crate::fox_tour_launch::シーン名.文字列())
        .then_some(crate::fox_tour_launch::シーン名)
        .ok_or_else(|| format!("大規模世界で選べないシーンである: {値}"))
}

pub(super) fn 数が読めない誤り文を組み立てる(名前: &str, 値: &str) -> String {
    format!("{名前}の値を数として読めない({値})")
}
