// Подключаем трейт `ComponentHandle`, который даёт доступ к методам управления окнами (например, .window(), .show(), .set_maximized())
use slint::ComponentHandle;

// slint::include_modules!();
// Эта строчка закомментирована, потому что ты вместо неё используешь `slint::slint!` макрос ниже, он импортирует компоненты вручную.

// Макрос `slint!` позволяет явно импортировать и экспортировать Slint-компоненты из .slint файлов.
slint::slint!(
    import { AppWindow  } from "ui/app-window.slint";   // Главный компонент (главное окно)
    import { SecondWindow} from "ui/second_window.slint"; // Второе окно, которое мы будем открывать по кнопке
    export { AppWindow, SecondWindow } // Экспортируем оба компонента наружу в Rust-код
);

// Главная функция, точка входа в программу
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Создаём экземпляр главного окна
    let ui = AppWindow::new()?; // Если произойдёт ошибка — программа сразу завершится

    // Создаём второе окно
    let sec_win = SecondWindow::new()?; // Это окно пока не отображается, мы его покажем позже

    // Создаём слабую ссылку на второе окно
    let weak_second = sec_win.as_weak(); // Нужно для безопасного использования внутри замыканий

    // Клонируем слабую ссылку для второго обработчика
    let weak_sec_clone = weak_second.clone(); // Это будет использоваться в обработчике закрытия

    // Получаем слабую ссылку на главное окно
    let handle = ui.as_weak(); // Мы будем использовать его внутри invoke_from_event_loop

    // Устанавливаем обработчик на кастомный callback `open_second_window`, который вызывается из .slint-файла AppWindow
    ui.on_open_second_window(move || {
        // Проверяем, удалось ли обновить слабую ссылку до сильной
        if let Some(win) = weak_second.upgrade() {
            // Если бы мы использовали флаг, могли бы включить его здесь:
            // win.set_second_window_visible(true);

            // Разворачиваем окно во весь экран
            win.window().set_maximized(true);

            // Показываем окно (без unwrap можно было бы отловить ошибку, но здесь unwrap допустим)
            win.show().unwrap();
        }
    });

    // Устанавливаем обработчик на callback `close()` из SecondWindow, вызываемый, например, при нажатии кнопки "Закрыть"
    sec_win.on_close(move || {
        // Проверяем, доступно ли окно
        if let Some(win) = weak_sec_clone.upgrade() {
            // Меняем заголовок окна
            win.set_title_text("Иди в жопу".into()); // ❗Жёсткий текст, можно заменить при необходимости

            // Прячем окно (если бы нужно было), но закомментировано
            win.window().hide().unwrap();
        }
    });

    // Выполняем блок кода в event loop (после полной инициализации Slint UI)
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(ui) = handle.upgrade() {
            // Разворачиваем главное окно
            ui.window().set_maximized(true);
        }
    });

    // Запускаем главный event loop — пользователь может взаимодействовать с UI
    ui.run()?; // Ждём завершения

    Ok(()) // Возвращаем успешное завершение
}
