//! @explain シーンとプレハブが共有するメッシュの頂点数、インデックス、プリミティブ区間の確認。

use super::{シーン内容の読み書きError, バイト列の読み書きError, メッシュの読み書きError, メッシュデータ, メッシュプリミティブ, 材質割当の確認Error};

pub(super) fn checkメッシュの形(メッシュ: &メッシュデータ) -> Result<(), シーン内容の読み書きError> {
    check頂点とインデックス(メッシュ)?;
    let 頂点数 = メッシュ.頂点一覧.len();
    checkプリミティブの件数(メッシュ.プリミティブ列.len())?;
    for プリミティブ in &メッシュ.プリミティブ列 {
        check区間(プリミティブ, &メッシュ.インデックス一覧, 頂点数)?;
    }
    Ok(())
}

pub(super) fn check頂点の件数(頂点数: usize) -> Result<(), メッシュの読み書きError> {
    if 頂点数 == 0 {
        return Err(メッシュの読み書きError::頂点なし);
    }
    Ok(())
}

pub(super) fn checkインデックスの件数(件数: usize) -> Result<(), メッシュの読み書きError> {
    if 件数 == 0 {
        return Err(メッシュの読み書きError::インデックスなし);
    }
    Ok(())
}

pub(super) fn check頂点とインデックス(メッシュ: &メッシュデータ) -> Result<(), メッシュの読み書きError> {
    let 頂点数 = メッシュ.頂点一覧.len();
    check頂点の件数(頂点数)?;
    checkインデックスの件数(メッシュ.インデックス一覧.len())?;
    for &インデックス in &メッシュ.インデックス一覧 {
        checkインデックス(インデックス, 頂点数)?;
    }
    Ok(())
}

pub(super) fn checkインデックス(インデックス: u32, 頂点数: usize) -> Result<(), メッシュの読み書きError> {
    if usize::try_from(インデックス).map_or(true, |値| 値 >= 頂点数) {
        return Err(メッシュの読み書きError::インデックス範囲外 { インデックス, 頂点数 });
    }
    Ok(())
}

pub(super) fn checkプリミティブの件数(件数: usize) -> Result<(), 材質割当の確認Error> {
    if 件数 == 0 {
        return Err(材質割当の確認Error::プリミティブなし);
    }
    Ok(())
}

pub(super) fn check区間(プリミティブ: &メッシュプリミティブ, インデックス一覧: &[u32], 頂点数: usize) -> Result<(), シーン内容の読み書きError> {
    if プリミティブ.インデックス数 == 0 {
        return Err(材質割当の確認Error::空のプリミティブ.into());
    }
    let 終端 = プリミティブ.インデックス開始.checked_add(プリミティブ.インデックス数).ok_or(バイト列の読み書きError::長さ表現不能)?;
    let Some(区間) = インデックス一覧.get(プリミティブ.インデックス開始..終端) else {
        return Err(材質割当の確認Error::区間範囲外 {
            開始: プリミティブ.インデックス開始,
            件数: プリミティブ.インデックス数,
            インデックス数: インデックス一覧.len(),
        }
        .into());
    };
    for &インデックス in 区間 {
        let 頂点番号 = プリミティブ.頂点基準.checked_add(インデックス).ok_or(バイト列の読み書きError::長さ表現不能)?;
        if usize::try_from(頂点番号).map_or(true, |値| 値 >= 頂点数) {
            return Err(材質割当の確認Error::頂点範囲外 { 頂点番号, 頂点数 }.into());
        }
    }
    Ok(())
}
