import type { 道具の種類の名前 } from '../../../生成/Webの契約.ts'
import type { 木の位置 } from './木の位置.ts'

// 開く要求とは、行を押した結果、道具で開くことになったファイルの、道具の種類と保存先のことである。
export interface 開く要求 {
    readonly 道具: 道具の種類の名前
    readonly 保存先: 木の位置
}
