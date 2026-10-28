import { ButtonC } from 'sengen-ui'
import { ボタンのクラス } from '../../../シェル/道具のページの契約/index.ts'
import type { 章の表示用の素データ } from '../../../生成/物語編集.ts'
import type { 物語編集のページの状態 } from '../ページの状態/index.ts'
import { 章の見出し } from './章の見出し.ts'
import { 章の選択の属性, 章項目のクラス } from './style.css.ts'

// 章項目とは、章1つの見出しを見せ、押すとその章を選ぶボタンのことである。指で押せる高さを持つ。
export class 章項目 extends ButtonC {
    private 識別子: string | undefined
    private 見出しの今 = ''

    constructor(状態: 物語編集のページの状態) {
        super({ class: [ボタンのクラス, 章項目のクラス] })
        this.onClick(() => {
            if (this.識別子 !== undefined) 状態.章を選ぶ(this.識別子)
        })
    }

    映す(章: 章の表示用の素データ, 選ばれているか: boolean): void {
        this.識別子 = 章.識別子
        const 見出し = 章の見出し(章)
        if (見出し !== this.見出しの今) {
            this.見出しの今 = 見出し
            this.setTextContent(見出し)
        }
        this.toggleAttribute(章の選択の属性.attribute, 選ばれているか, 章の選択の属性.value.選択中)
    }
}
