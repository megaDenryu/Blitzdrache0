import type { 基準, 起動の印 } from '../../生成/Webの契約.ts'
import type { 文書タブ, 文書タブの番号 } from './文書タブ.ts'

// 文書タブの集まりとは、開いている文書タブを開いた順に並べ、そのうち1つを選んでいる状態のことである。
// 追加・選ぶ・閉じるのたびに、変化の知らせ先を呼ぶ。
export class 文書タブの集まり {
    private readonly 並び: 文書タブ[] = []
    private 選んでいる番号: 文書タブの番号 | null = null
    private 次の番号 = 1

    constructor(private readonly 変化の知らせ先: () => void) {}

    // 作る関数は、払い出した番号を受けてタブを作る。番号の払い出しをこの集まりに閉じるためである。
    追加して選ぶ(作る: (番号: 文書タブの番号) => 文書タブ): 文書タブ {
        const タブ = 作る(this.次の番号)
        this.次の番号 += 1
        this.並び.push(タブ)
        this.選んでいる番号 = タブ.番号
        this.変化の知らせ先()
        return タブ
    }

    全部(): readonly 文書タブ[] {
        return this.並び
    }

    // 起動の印も比べる。エディターを起動し直すと、同じ識別子が別の編集ファイルを指しうるためである。版は比べない。
    基準で探す(基準: 基準): 文書タブ | undefined {
        return this.編集ファイルで探す(基準.起動の印, 基準.識別子)
    }

    編集ファイルで探す(起動の印: 起動の印, 識別子: number): 文書タブ | undefined {
        return this.並び.find((タブ) => タブ.基準().識別子 === 識別子 && タブ.基準().起動の印 === 起動の印)
    }

    番号で探す(番号: 文書タブの番号): 文書タブ | undefined {
        return this.並び.find((タブ) => タブ.番号 === 番号)
    }

    選んでいるタブ(): 文書タブ | null {
        return this.並び.find((タブ) => タブ.番号 === this.選んでいる番号) ?? null
    }

    選ぶ(番号: 文書タブの番号): void {
        if (!this.並び.some((タブ) => タブ.番号 === 番号)) return
        this.選んでいる番号 = 番号
        this.変化の知らせ先()
    }

    // 選んでいるタブを閉じたときは、閉じた位置の隣のタブを選ぶ。閉じたタブの映し終えを待つ送信は、映せなかったとして終わらせる。
    閉じる(番号: 文書タブの番号): void {
        const 閉じるタブ = this.番号で探す(番号)
        if (閉じるタブ === undefined) return
        const 位置 = this.並び.indexOf(閉じるタブ)
        this.並び.splice(位置, 1)
        閉じるタブ.閉じる()
        if (this.選んでいる番号 === 番号) {
            this.選んでいる番号 = this.並び[Math.min(位置, this.並び.length - 1)]?.番号 ?? null
        }
        this.変化の知らせ先()
    }
}
