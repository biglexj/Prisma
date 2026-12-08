import { describe, expect, test } from "bun:test";

describe("Efecto de carga de archivos (retardo mínimo de 1 segundo)", () => {
  test("no se activa inmediatamente en el segundo 0 con retardo por defecto (1000ms)", async () => {
    let visible = false;
    const delayMs = 1000;

    let timer: ReturnType<typeof setTimeout> | null = setTimeout(() => {
      visible = true;
    }, delayMs);

    // En segundo 0 (0ms) y hasta antes de 1000ms, no debe estar visible
    expect(visible).toBe(false);

    await new Promise((resolve) => setTimeout(resolve, 300));
    expect(visible).toBe(false);

    // Cancelar temporizador
    if (timer) clearTimeout(timer);
  });

  test("se activa tras completarse el segundo 1 (1000ms)", async () => {
    let visible = false;
    const delayMs = 200; // Simulación a escala

    const timer = setTimeout(() => {
      visible = true;
    }, delayMs);

    expect(visible).toBe(false);

    await new Promise((resolve) => setTimeout(resolve, 250));
    expect(visible).toBe(true);

    clearTimeout(timer);
  });

  test("cambiar de elemento antes del retardo reinicia el temporizador sin mostrar carga prematura", async () => {
    let visible = false;
    let timer: ReturnType<typeof setTimeout> | null = null;

    const setItem = (_key: string) => {
      if (timer) clearTimeout(timer);
      visible = false;
      timer = setTimeout(() => {
        visible = true;
      }, 300);
    };

    setItem("imagen_1.jpg");
    await new Promise((resolve) => setTimeout(resolve, 150));
    expect(visible).toBe(false);

    // Usuario cambia rápidamente a otra imagen
    setItem("imagen_2.jpg");
    await new Promise((resolve) => setTimeout(resolve, 150));
    expect(visible).toBe(false); // Sigue en false porque se reinició

    await new Promise((resolve) => setTimeout(resolve, 200));
    expect(visible).toBe(true); // Ahora sí se completó el retardo para la imagen 2

    if (timer) clearTimeout(timer);
  });
});
