type Child = Node | string | null | false

/** Builds an element. Text always becomes a text node, so board content is never markup. */
export function el<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  attrs: Record<string, string | boolean> = {},
  ...children: Child[]
): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag)
  for (const [name, value] of Object.entries(attrs)) {
    if (value === true) node.setAttribute(name, "")
    else if (value !== false) node.setAttribute(name, value)
  }
  node.append(...children.filter((c): c is Node | string => c !== null && c !== false))
  return node
}

export function button(label: string, onClick: () => void, attrs: Record<string, string | boolean> = {}): HTMLButtonElement {
  const node = el("button", { type: "button", ...attrs }, label)
  node.addEventListener("click", onClick)
  return node
}
