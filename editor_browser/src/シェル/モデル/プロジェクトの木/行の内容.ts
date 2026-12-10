import type { プロジェクトフォルダーからの相対パスの表記 } from '../../../生成/Webの契約.ts'
import type { 開き方 } from './項目の文.ts'

// 行の内容とは、木に出す行1つを画面へ映すための、変わらない値のことである。深さは、プロジェクトの直下の項目を0とする。
export interface フォルダーの行の内容 {
    readonly 行の種類: 'フォルダー'
    readonly 位置: プロジェクトフォルダーからの相対パスの表記
    readonly 名前: string
    readonly 深さ: number
    readonly 開いているか: boolean
    readonly 選ばれているか: boolean
}

export interface ファイルの行の内容 {
    readonly 行の種類: 'ファイル'
    readonly 位置: プロジェクトフォルダーからの相対パスの表記
    readonly 名前: string
    readonly 深さ: number
    readonly 選ばれているか: boolean
    readonly 種類の見出し: string
    readonly 自動保存の文: string | null
    readonly 開き方: 開き方
}

export type 行の内容 = フォルダーの行の内容 | ファイルの行の内容
