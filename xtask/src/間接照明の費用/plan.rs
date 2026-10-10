//! 実行の指定の引数解釈。
//! 担当するのは引数の語から実行の指定を作ることだけであり、どの条件をどの順で起動するかは`schedule`が、1回ぶんの起動は`run`が、値の読み取りは`parse`が持つ。

use super::error::間接照明の費用計測Error;
use crate::acceptance::描画フレーム数;

pub(super) struct 実行の指定 {
    pub(super) フレーム数: 描画フレーム数, // 1実行あたりに描くフレーム数。計器の窓は直近60フレームであり、既定はその倍以上を先に流して窓を整える
    pub(super) 一日内秒: Option<String>,   // `--time-of-day`で与えられた一日内秒。指定が無ければ世界の空の宣言の既定時刻で走る
}

/// 既定のフレーム数。`sky-lut`が1条件を走らせる長さと同じであり、計器の60フレーム窓の2倍以上を先に流す。
const 既定のフレーム数: u32 = 160;

const フレーム数の引数名: &str = "--frames";
const 一日内秒の引数名: &str = "--time-of-day";

pub(super) fn try_引数を読む(引数一覧: &[String]) -> Result<実行の指定, 間接照明の費用計測Error> {
    let mut フレーム数 = 既定のフレーム数;
    let mut 一日内秒 = None;
    let mut 残り = 引数一覧.iter();
    while let Some(語) = 残り.next() {
        match 語.as_str() {
            フレーム数の引数名 => フレーム数 = try_数を読む(フレーム数の引数名, 残り.next())?,
            一日内秒の引数名 => 一日内秒 = Some(try_小数の語を読む(一日内秒の引数名, 残り.next())?),
            _ => return Err(間接照明の費用計測Error::知らない引数を渡された { 語: 語.clone() }),
        }
    }
    if フレーム数 == 0 {
        return Err(間接照明の費用計測Error::フレーム数が零である);
    }
    Ok(実行の指定 {
        フレーム数: 描画フレーム数::new(フレーム数),
        一日内秒,
    })
}

fn try_数を読む(引数名: &'static str, 語: Option<&String>) -> Result<u32, 間接照明の費用計測Error> {
    let 語 = try_値の語を求める(引数名, 語)?;
    語.parse().map_err(|_| 間接照明の費用計測Error::引数の値を数として読めない { 引数名, 語: 語.clone() })
}

/// 一日内秒は子プロセスへそのまま渡すため語のまま持つ。ここで数として読むのは、書き誤りを起動前に落とすためである。
fn try_小数の語を読む(引数名: &'static str, 語: Option<&String>) -> Result<String, 間接照明の費用計測Error> {
    let 語 = try_値の語を求める(引数名, 語)?;
    語.parse::<f64>().map_err(|_| 間接照明の費用計測Error::引数の値を数として読めない { 引数名, 語: 語.clone() })?;
    Ok(語.clone())
}

fn try_値の語を求める<'語>(引数名: &'static str, 語: Option<&'語 String>) -> Result<&'語 String, 間接照明の費用計測Error> {
    語.ok_or(間接照明の費用計測Error::引数の次に値が無い { 引数名 })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn 既定はフレーム数160で時刻の指定が無い() {
        let 指定 = try_引数を読む(&[]).unwrap();
        assert_eq!(指定.フレーム数, 描画フレーム数::new(既定のフレーム数));
        assert!(指定.一日内秒.is_none());
    }

    #[test]
    fn 知らない引数と零フレームは落とす() {
        assert!(try_引数を読む(&["--rounds".to_string()]).is_err());
        assert!(try_引数を読む(&["--frames".to_string(), "0".to_string()]).is_err());
        assert!(try_引数を読む(&["--time-of-day".to_string(), "昼".to_string()]).is_err());
    }

    #[test]
    fn 値の指定は語のまま持つ() {
        let 指定 = try_引数を読む(&["--time-of-day".to_string(), "61200".to_string()]).unwrap();
        assert_eq!(指定.一日内秒.as_deref(), Some("61200"));
    }
}
