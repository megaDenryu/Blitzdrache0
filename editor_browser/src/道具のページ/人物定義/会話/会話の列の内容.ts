import type { 会話の行の表示用の素データ } from '../../../生成/人物定義.ts'

// 会話の列の内容とは、会話の列1つが映すために受け取る、選んでいる場面の番号(0から)と、その会話の行と、人物の名前と、話者の候補をまとめた値のことである。
export interface 会話の列の内容 {
    readonly 場面: number
    readonly 行List: readonly 会話の行の表示用の素データ[]
    readonly 人物の名前: string
    readonly 話者の候補List: readonly string[]
}
