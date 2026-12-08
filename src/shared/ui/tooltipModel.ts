export function tooltipPosition(anchor: { left: number; top: number; width: number; bottom: number },
  bubble: { width: number; height: number }, viewport: { width: number; height: number }) {
  const margin = 8;
  const above = anchor.top - bubble.height - 6;
  return {
    left: Math.max(margin, Math.min(anchor.left + (anchor.width - bubble.width) / 2, viewport.width - bubble.width - margin)),
    top: Math.max(margin, Math.min(above >= margin ? above : anchor.bottom + 6, viewport.height - bubble.height - margin)),
  };
}

export function tooltipText(raw: string, visible: string, truncated: boolean): string {
  const text = raw.trim();
  if (!text || (visible.trim() && !truncated)) return "";
  // Los nombres recortados necesitan el contenido completo, sin resumirlo.
  return truncated ? text : simplifyTooltipText(text);
}

export function simplifyTooltipText(raw: string): string {
  const text = raw.replace(/\s*\([^)]*\)/g, "").split(/\s+[·|]\s+/)[0].trim();
  if (/ecualizador/i.test(text)) return "Abrir el ecualizador";
  if (/picture-in-picture/i.test(text)) return "Ventana flotante";
  if (/^mover .*papelera/i.test(text)) return "Eliminar";
  if (/^pistas de audio/i.test(text)) return "Pistas de audio";
  if (/^barajar cola/i.test(text)) return "Barajar cola";
  if (/^enviar a .*galer[ií]a/i.test(text)) return "Enviar al móvil";
  if (/^desbloquear ventana/i.test(text)) return "Desbloquear ventana";
  if (/^bloquear\s*\/\s*fijar ventana/i.test(text)) return "Fijar ventana";
  if (/^(añadir|quitar) (?:a|de) favoritos$/i.test(text)) return text;
  if (text.split(/\s+/).length <= 3) return text;
  const action = text.match(/^(previsualizar|editar|eliminar|reproducir|detener|descargar|copiar|refrescar|limpiar|activar|desactivar|conectar|desconectar|ocultar|mostrar)\b/i);
  return action?.[0] ?? text.split(/\s+/).slice(0, 2).join(" ");
}
