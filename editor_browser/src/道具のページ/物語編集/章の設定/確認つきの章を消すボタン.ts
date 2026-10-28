import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import { 確認待ちの属性, 章を消すボタンのクラス } from './style.css.ts'

const 普段の文 = '章を消す'
const 確認待ちの文 = '本当に消す(もう一度押す)'
// 確認待ちのまま放っておいた押し間違いが、後の1回の押下で通らないよう、一定の時間で普段へ戻す。
const 確認待ちの長さ = 3000

// 確認つきの章を消すボタンとは、1回目に押すと確認待ちになり、確認待ちの間にもう一度押すと章を消す操作を呼ぶボタンのことである。
// 章を消すのは取り消せない操作であり、確認の画面を重ねると執筆の流れが切れるため、ボタンの文で確認する。
// 確認待ちは、一定の時間が過ぎるか、対象の章が変わるか、片付けるときに解く。
export class 確認つきの章を消すボタン extends 押せるボタン {
    private 確認待ちの時計: ReturnType<typeof setTimeout> | undefined

    constructor(private readonly 消す: () => void) {
        super(普段の文)
        this.addClass(章を消すボタンのクラス)
        this.onClick(() => this.押された())
    }

    確認待ちを解く(): void {
        this.時計を止める()
        this.setTextContent(普段の文)
        this.toggleAttribute(確認待ちの属性.attribute, false)
    }

    片付ける(): void {
        this.時計を止める()
    }

    private 押された(): void {
        if (this.確認待ちの時計 !== undefined) {
            this.確認待ちを解く()
            this.消す()
            return
        }
        this.setTextContent(確認待ちの文)
        this.toggleAttribute(確認待ちの属性.attribute, true, 確認待ちの属性.value.確認待ち)
        this.確認待ちの時計 = setTimeout(() => this.確認待ちを解く(), 確認待ちの長さ)
    }

    private 時計を止める(): void {
        if (this.確認待ちの時計 === undefined) return
        clearTimeout(this.確認待ちの時計)
        this.確認待ちの時計 = undefined
    }
}
