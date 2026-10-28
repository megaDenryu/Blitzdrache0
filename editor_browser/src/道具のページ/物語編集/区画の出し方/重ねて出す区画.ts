import { div, DivC, span, type HtmlComponentChild } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 開閉の持ち主 } from './開閉の持ち主.ts'
import { 開いている属性, 覆いのクラス, 見出し行のクラス, 見出しの文のクラス, 重ねた箱のクラス } from './style.css.ts'

// 重ねて出す区画とは、開いている間だけ、画面全体を覆って中身を重ねて出す区画のことである。広い画面の登場人物の区画とキー割り当ての区画が使う。
// 覆いか閉じるボタンを押すと閉じる(中身を押しても閉じない)。開いているかは、開閉の持ち主が持つ。映すとき、持ち主の今の値を属性へ映す。
export class 重ねて出す区画 extends DivC {
    constructor(
        見出し: string,
        中身: HtmlComponentChild,
        private readonly 持ち主: 開閉の持ち主,
    ) {
        super({ class: 覆いのクラス })
        this.onClick(() => this.閉じる())
        const 閉じるボタン = new 押せるボタン('閉じる').onClick(() => this.閉じる())
        const 箱 = div({ class: 重ねた箱のクラス }).childs([
            div({ class: 見出し行のクラス }).childs([span({ class: 見出しの文のクラス, text: 見出し }), 閉じるボタン]),
            中身,
        ])
        箱.onClick((イベント) => イベント.stopPropagation())
        this.child(箱)
    }

    映す(): void {
        this.toggleAttribute(開いている属性.attribute, this.持ち主.開いているか(), 開いている属性.value.開いている)
    }

    private 閉じる(): void {
        if (this.持ち主.開いているか()) this.持ち主.切り替える()
    }
}
