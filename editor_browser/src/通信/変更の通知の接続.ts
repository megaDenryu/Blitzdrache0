import type { 変更の通知 } from '../生成/Webの契約.ts'

export type 接続の状態 = '接続している' | '切れた' | '再接続している'

export type 購読の解除 = () => void

// 再接続を試みる間隔の目安(ミリ秒)。
export const 再接続の間隔 = 1000

// 変更の通知の WebSocket を1本持ち、切れたら決まった間隔で再接続する。
// 状態の変化と、届いた通知を購読者へ知らせる。「接続した」の起動の印の扱いはシェルの仕事であり、この層は通知をそのまま渡す。
// WebSocket は外から作り方を受け取り、グローバルの WebSocket を直に呼ばない。
export class 変更の通知の接続 {
    private 今の状態: 接続の状態 = '再接続している'
    private 止めたか = false
    private 今のソケット: WebSocket | null = null
    private 次の試みの予約: ReturnType<typeof setTimeout> | null = null
    private readonly 状態の購読者 = new Set<(状態: 接続の状態) => void>()
    private readonly 通知の購読者 = new Set<(通知: 変更の通知) => void>()

    constructor(
        private readonly 接続先のURL: string,
        private readonly WebSocketを開く: (url: string) => WebSocket,
    ) {}

    状態(): 接続の状態 {
        return this.今の状態
    }

    状態を購読する(受け手: (状態: 接続の状態) => void): 購読の解除 {
        this.状態の購読者.add(受け手)
        return () => this.状態の購読者.delete(受け手)
    }

    通知を購読する(受け手: (通知: 変更の通知) => void): 購読の解除 {
        this.通知の購読者.add(受け手)
        return () => this.通知の購読者.delete(受け手)
    }

    開始する(): void {
        if (this.今のソケット !== null || this.次の試みの予約 !== null) return
        this.止めたか = false
        this.接続を試みる()
    }

    止める(): void {
        this.止めたか = true
        if (this.次の試みの予約 !== null) {
            clearTimeout(this.次の試みの予約)
            this.次の試みの予約 = null
        }
        const ソケット = this.今のソケット
        this.今のソケット = null
        ソケット?.close()
    }

    private 接続を試みる(): void {
        this.次の試みの予約 = null
        if (this.止めたか || this.今のソケット !== null) return
        const ソケット = this.WebSocketを開く(this.接続先のURL)
        this.今のソケット = ソケット
        ソケット.onopen = () => {
            if (this.今のソケット === ソケット) this.状態を変える('接続している')
        }
        ソケット.onmessage = (受信) => {
            if (this.今のソケット !== ソケット) return
            if (typeof 受信.data === 'string') {
                const 通知: 変更の通知 = JSON.parse(受信.data)
                this.通知の購読者.forEach((受け手) => 受け手(通知))
            }
        }
        ソケット.onclose = () => {
            if (this.今のソケット !== ソケット) return
            this.今のソケット = null
            this.切れた()
        }
        this.状態を変える('再接続している')
    }

    private 切れた(): void {
        if (this.止めたか) return
        this.状態を変える('切れた')
        if (this.止めたか || this.今のソケット !== null || this.次の試みの予約 !== null) return
        this.次の試みの予約 = setTimeout(() => this.接続を試みる(), 再接続の間隔)
    }

    private 状態を変える(新しい状態: 接続の状態): void {
        if (this.今の状態 === 新しい状態) return
        this.今の状態 = 新しい状態
        this.状態の購読者.forEach((受け手) => 受け手(新しい状態))
    }
}
