import type { 開き方 } from './開き方.ts'
import type { 木の位置 } from './木の位置.ts'

// 行の内容とは、木に出す行1つを画面へ映すための、変わらない値のことである。深さは、プロジェクトの直下の項目を0とする。名前は位置から読む。
export interface フォルダーの行の内容 {
    readonly 行の種類: 'フォルダー'
    readonly 位置: 木の位置
    readonly 深さ: number
    readonly 開いているか: boolean
    readonly 選ばれているか: boolean
}

// 見せる理由は、選んでいる間だけ行の下に出す、開けない理由の文である。開けるとき、選んでいないときは null である。
export interface ファイルの行の内容 {
    readonly 行の種類: 'ファイル'
    readonly 位置: 木の位置
    readonly 深さ: number
    readonly 選ばれているか: boolean
    readonly 種類の見出し: string
    readonly 自動保存の文: string | null
    readonly 開き方: 開き方
    readonly 見せる理由: string | null
}

export type 行の内容 = フォルダーの行の内容 | ファイルの行の内容
