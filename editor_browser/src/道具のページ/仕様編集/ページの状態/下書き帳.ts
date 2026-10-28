import type { 仕様データの素データ } from '../../../生成/仕様編集.ts'
import type { 欄の鍵, 文字の欄の宛先 } from './文字の欄の宛先.ts'
import type { 消した要素 } from './消した要素.ts'
import { 素データが等しいか } from './素データの等しさ.ts'

// 入力中は、打っている途中か、確定の前である。未送信は、確定したが送れなかったことである。
// 食い違ったは、打ち始めたときの行のコピーと今の行が違い、送らずに止めたことである。
export type 下書きの状態 = '入力中' | '未送信' | '食い違った'

// 下書きとは、文字の欄の打っている途中の文を、宛先と打ち始めたときの宛先の行のコピーと組にして持つ値のことである。
export interface 下書き {
    readonly 宛先: 文字の欄の宛先
    readonly 行のコピー: unknown
    readonly 文: string
    readonly 状態: 下書きの状態
}

// 送信の前後の文書とは、自分の送信が適用されたときの、送る前に最後に映していた文書と、送った文書と、映した後の文書の組のことである。
export interface 送信の前後の文書 {
    readonly 送る前: 仕様データの素データ
    readonly 送った: 仕様データの素データ
    readonly 映した後: 仕様データの素データ
}

// 下書き帳とは、ページの状態が持つ、欄の鍵ごとの下書きの集まりと、宛先を見失った下書きの並びのことである。入力欄(DOM)は文を持たず、ここが持つ。
// 見失った下書きとは、自分の削除で宛先の位置が別の要素を指すようになった下書きのことである。欄の鍵では指さず、どの欄にも出さない。送らず、利用者が文を読んで捨てる。
// 書き換えるメソッドの戻り値は、画面の表示が変わったかである。打つだけで文が変わった場合は、表示が変わらない(入力欄が文を持っているため)。
export class 下書き帳 {
    private readonly 集まり = new Map<欄の鍵, 下書き>()
    private 見失った下書きList: readonly 下書き[] = []

    探す(鍵: 欄の鍵): 下書き | undefined {
        return this.集まり.get(鍵)
    }

    すべて(): readonly 下書き[] {
        return Array.from(this.集まり.values())
    }

    // 打ち始めの行のコピーは、最初の1回だけ取る。打っている間に取り直すと、相手の変更を食い違いとして見つけられなくなる。
    打つ(宛先: 文字の欄の宛先, 文: string, 今の行: unknown): boolean {
        const 既存 = this.集まり.get(宛先.鍵)
        if (既存 === undefined) {
            this.集まり.set(宛先.鍵, { 宛先, 行のコピー: structuredClone(今の行), 文, 状態: '入力中' })
            return true
        }
        const 状態 = 既存.状態 === '未送信' ? '入力中' : 既存.状態
        this.集まり.set(宛先.鍵, { ...既存, 宛先, 文, 状態 })
        return 状態 !== 既存.状態
    }

    状態を置く(鍵: 欄の鍵, 状態: 下書きの状態): boolean {
        const 既存 = this.集まり.get(鍵)
        if (既存 === undefined || 既存.状態 === 状態) return false
        this.集まり.set(鍵, { ...既存, 状態 })
        return true
    }

    // 送れた文と下書きの文が同じなら下書きを消す。送っている間にさらに打っていたなら、下書きを残し、行のコピーを送った後の行へ取り直す。
    送れたことを写す(鍵: 欄の鍵, 送った文: string, 送った後の行: unknown): boolean {
        const 既存 = this.集まり.get(鍵)
        if (既存 === undefined) return false
        if (既存.文 === 送った文) return this.集まり.delete(鍵)
        const 行のコピー = 送った後の行 === undefined ? 既存.行のコピー : structuredClone(送った後の行)
        this.集まり.set(鍵, { ...既存, 行のコピー, 状態: '入力中' })
        return true
    }

    // 利用者が、今の行を見たうえで、下書きを今の行へ付け替えて送り直すと決めたとき。
    付け替える(鍵: 欄の鍵, 今の行: unknown): boolean {
        const 既存 = this.集まり.get(鍵)
        if (既存 === undefined) return false
        this.集まり.set(鍵, { ...既存, 行のコピー: structuredClone(今の行), 状態: '未送信' })
        return true
    }

    // 自分の文字の欄の確定を含む文書が映ったとき、ほかの下書きの行のコピーを、その確定が行を変えた分だけ取り直す。
    // 打ち始めが送信の途中だった下書きは、コピーが送る前の行であり、送信の結果の行と違うために偽の食い違いが出るためである。
    // コピーが送る前の行と同じで、かつ映した後の行が送った文書の行と同じ(相手の変更が混ざっていない)ときだけ取り直す。相手の変更は取り込まない。
    コピーを取り直す(前後: 送信の前後の文書, 除く鍵: 欄の鍵): void {
        for (const [鍵, 下書き] of this.集まり) {
            if (鍵 === 除く鍵) continue
            const 前の行 = 下書き.宛先.行を読む(前後.送る前)
            const 後の行 = 下書き.宛先.行を読む(前後.映した後)
            if (前の行 === undefined || 後の行 === undefined) continue
            if (!素データが等しいか(下書き.行のコピー, 前の行) || !素データが等しいか(後の行, 下書き.宛先.行を読む(前後.送った))) continue
            this.集まり.set(鍵, { ...下書き, 行のコピー: structuredClone(後の行) })
        }
    }

    // 自分の削除が適用されて、宛先の位置が別の要素を指すようになった下書きを、見失った下書きへ移す。入力中の下書きは移さない(打っている入力欄が、その下書きを持ち続けているため)。
    見失わせる(消した: 消した要素): boolean {
        const 動く下書きList = this.すべて().filter((下書き) => 下書き.状態 !== '入力中' && 下書き.宛先.位置が動くか(消した))
        動く下書きList.forEach((下書き) => this.集まり.delete(下書き.宛先.鍵))
        this.見失った下書きList = [...this.見失った下書きList, ...動く下書きList]
        return 動く下書きList.length > 0
    }

    見失った下書き(): readonly 下書き[] {
        return this.見失った下書きList
    }

    // 渡された下書きそのものを、集まりか見失った下書きから捨てる。同じ鍵の別の下書きは捨てない(見失った下書きの鍵は、位置が詰まった別の要素の鍵と重なるため)。
    この下書きを捨てる(捨てる下書き: 下書き): boolean {
        if (this.集まり.get(捨てる下書き.宛先.鍵) === 捨てる下書き) return this.集まり.delete(捨てる下書き.宛先.鍵)
        const 残り = this.見失った下書きList.filter((下書き) => 下書き !== 捨てる下書き)
        if (残り.length === this.見失った下書きList.length) return false
        this.見失った下書きList = 残り
        return true
    }

    捨てる(鍵: 欄の鍵): boolean {
        return this.集まり.delete(鍵)
    }
}
