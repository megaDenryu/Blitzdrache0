import { div, DivC, span } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 警告の表示用の素データ } from '../../../生成/人物定義.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { 警告の行のクラス, 警告の種類のクラス, 警告の文のクラス } from './style.css.ts'

// 警告の行とは、警告1件の種類と文を出し、場面を指す警告には、その場面を選ぶボタンを添える部品のことである。
// 種類と文と場面の番号は、素データが持つ値をそのまま出す。場面の番号は0から数えるので、ボタンの文には1を足して出す。
export class 警告の行 extends DivC {
    constructor(警告: 警告の表示用の素データ, 状態: 人物定義のページの状態) {
        super({ class: 警告の行のクラス })
        this.childs([span({ class: 警告の種類のクラス, text: 警告.種類 }), div({ class: 警告の文のクラス, text: 警告.文 })])
        const 場面 = 警告.場面
        if (場面 !== null) this.child(new 押せるボタン(`場面${場面 + 1}を選ぶ`).onClick(() => 状態.場面を選ぶ(場面)))
    }
}
