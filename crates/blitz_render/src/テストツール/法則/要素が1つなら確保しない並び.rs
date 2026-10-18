//! 要素が1つなら確保しない並びが、足した順にスライスとして読め、その場で書き換えられることの検査。

use crate::要素が1つなら確保しないlistdef::要素が1つなら確保しないList;

#[test]
fn 足した順にスライスとして読める() {
    let 並び: 要素が1つなら確保しないList<u32> = [3, 1, 2].into_iter().collect();
    assert_eq!(&*並び, &[3, 1, 2]);
}

#[test]
fn 書き換えのための参照で要素を書き換えられる() {
    let mut 並び: 要素が1つなら確保しないList<u32> = std::iter::once(0).collect();
    for 要素 in 並び.iter_mut() {
        *要素 = 5;
    }
    assert_eq!(&*並び, &[5]);
}
