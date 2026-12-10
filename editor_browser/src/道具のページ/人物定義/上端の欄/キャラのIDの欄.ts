import { DivC, InputC, span } from 'sengen-ui'
import { 入力欄のクラス, 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import { IDの全部の欄のクラス, キャラのIDの欄のクラス, 欄の名前のクラス } from './style.css.ts'

const 短く出す文字数 = 8

// キャラのIDの欄とは、キャラのID を短く出し、押すと全部を選んだ状態の文字で出す欄のことである。
// クリップボードの API は、HTTPS か localhost でしか使えず、スマホが IP アドレスへ http でつなぐ形で落ちる。そのため、写すのは利用者に任せ、全部を選んだ状態で出す。
export class キャラのIDの欄 extends DivC {
    private 識別子の今: string | undefined
    private 全部を出している = false
    private readonly 短い表示のボタン = new 押せるボタン('')
    private readonly 全部の欄 = new InputC({ class: [入力欄のクラス, IDの全部の欄のクラス] })

    constructor() {
        super({ class: キャラのIDの欄のクラス })
        this.全部の欄.setAttribute('readonly', '')
        this.全部の欄.setAttribute('aria-label', 'キャラのID(全部)')
        this.全部の欄.toggleAttribute('hidden', true, '')
        this.短い表示のボタン.setTooltip('押すと、キャラのID の全部を、選んだ状態で出す')
        this.短い表示のボタン.onClick(() => this.全部の出し入れ())
        this.childs([span({ class: 欄の名前のクラス, text: 'キャラのID' }), this.短い表示のボタン, this.全部の欄])
    }

    映す(識別子: string): void {
        if (識別子 === this.識別子の今) return
        this.識別子の今 = 識別子
        this.短い表示のボタン.setTextContent(`${識別子.slice(0, 短く出す文字数)}…`)
        this.全部の欄.setValue(識別子)
    }

    private 全部の出し入れ(): void {
        this.全部を出している = !this.全部を出している
        this.全部の欄.toggleAttribute('hidden', !this.全部を出している, '')
        if (this.全部を出している) this.全部の欄.focus().selectAll()
    }
}
