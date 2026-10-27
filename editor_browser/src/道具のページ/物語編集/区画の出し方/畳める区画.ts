import { div, DivC, type HtmlComponentChild } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 開閉の持ち主 } from './開閉の持ち主.ts'
import { 開いている属性, 畳める中身のクラス, 畳める区画のクラス, 畳める見出しのクラス } from './style.css.ts'

// 畳める区画とは、見出しのボタンを押すと中身を開閉する、画面の流れの中の区画のことである。狭い画面の章の設定と登場人物の区画が使う。
// 開いているかは、開閉の持ち主が持つ。見出しのボタンの文は、押すとどうなるかを言う(開いていれば閉じる、閉じていれば開く)。
export class 畳める区画 extends DivC {
    private readonly 見出しボタン: 押せるボタン
    private 見出しの今 = ''

    constructor(
        private readonly 見出し: string,
        中身: HtmlComponentChild,
        private readonly 持ち主: 開閉の持ち主,
    ) {
        super({ class: 畳める区画のクラス })
        this.見出しボタン = new 押せるボタン(見出し).addClass(畳める見出しのクラス)
        this.見出しボタン.onClick(() => {
            持ち主.切り替える()
            this.映す()
        })
        this.childs([this.見出しボタン, div({ class: 畳める中身のクラス }).child(中身)])
        this.映す()
    }

    映す(): void {
        const 開いているか = this.持ち主.開いているか()
        this.toggleAttribute(開いている属性.attribute, 開いているか, 開いている属性.value.開いている)
        const 見出し = 開いているか ? `${this.見出し}を閉じる` : `${this.見出し}を開く`
        if (見出し === this.見出しの今) return
        this.見出しの今 = 見出し
        this.見出しボタン.setTextContent(見出し)
        this.見出しボタン.setAttribute('aria-expanded', String(開いているか))
    }
}
