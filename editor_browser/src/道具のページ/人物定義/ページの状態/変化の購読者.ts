export type 購読の解除 = () => void

// 変化の購読者とは、ページの状態が変わったと知らせる相手(配置の結線)を、購読している間だけ持つものである。
export class 変化の購読者 {
    private readonly 受け手の集まり = new Set<() => void>()

    購読する(受け手: () => void): 購読の解除 {
        this.受け手の集まり.add(受け手)
        return () => this.受け手の集まり.delete(受け手)
    }

    知らせる(): void {
        this.受け手の集まり.forEach((受け手) => 受け手())
    }
}
