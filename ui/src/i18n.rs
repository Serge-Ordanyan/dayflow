pub const LANGS: [(&str, &str); 3] = [("hy", "Հայերեն"), ("en", "English"), ("ru", "Русский")];

pub struct Text {
    pub eyebrow: &'static str, pub sub: &'static str, pub planner: &'static str,
    pub progress: &'static str, pub clear: &'static str, pub note: &'static str,
    pub reset: &'static str, pub confirm: &'static str, pub add: &'static str,
    pub write: &'static str, pub empty: &'static str, pub percent: &'static str,
    pub total: &'static str, pub count: &'static str, pub saved: &'static str,
    pub unsaved: &'static str, pub translating: &'static str, pub failed: &'static str,
    pub locale: &'static str,
}

const EN: Text = Text {
    eyebrow: "PERSONAL PRODUCTIVITY", sub: "One day. Two languages. Clear intentions.", planner: "DAILY PLANNER",
    progress: "Daily progress", clear: "Clear completed", note: "Small steps. Every single day.",
    reset: "Reset today's list", confirm: "Click again to delete all", add: "+ Add",
    write: "Write a task...", empty: "No tasks yet", percent: "{p}% completed",
    total: "{d} of {n} tasks", count: "Tasks: {n}", saved: "Saved locally on this device.",
    unsaved: "Storage unavailable. Keep the app open.", translating: "Translating…", failed: "Translation failed. Type it here.",
    locale: "en-GB",
};

const HY: Text = Text {
    eyebrow: "ԱՆՁՆԱԿԱՆ ԱՐԴՅՈՒՆԱՎԵՏՈՒԹՅՈՒՆ", sub: "Մեկ օր։ Երկու լեզու։ Հստակ նպատակներ։", planner: "ՕՐՎԱ ՊԼԱՆ",
    progress: "Օրվա առաջընթացը", clear: "Մաքրել արվածները", note: "Փոքր քայլեր։ Ամեն օր։",
    reset: "Մաքրել ամբողջ ցանկը", confirm: "Սեղմեք նորից՝ ջնջելու համար", add: "+ Ավելացնել",
    write: "Գրել առաջադրանքը...", empty: "Դեռ առաջադրանքներ չկան", percent: "Արված է {p}%",
    total: "Արված է {d}-ը {n}-ից", count: "Առաջադրանքներ՝ {n}", saved: "Պահված է այս սարքում։",
    unsaved: "Հնարավոր չէ պահել։ Մի փակեք ծրագիրը։", translating: "Թարգմանվում է…", failed: "Չհաջողվեց թարգմանել։ Գրեք այստեղ։",
    locale: "hy-AM",
};

const RU: Text = Text {
    eyebrow: "ЛИЧНАЯ ПРОДУКТИВНОСТЬ", sub: "Один день. Два языка. Ясные цели.", planner: "ПЛАН НА ДЕНЬ",
    progress: "Прогресс за день", clear: "Убрать выполненные", note: "Маленькие шаги. Каждый день.",
    reset: "Очистить список", confirm: "Нажмите ещё раз, чтобы удалить", add: "+ Добавить",
    write: "Напишите задачу...", empty: "Пока нет задач", percent: "Выполнено {p}%",
    total: "Выполнено {d} из {n}", count: "Задач: {n}", saved: "Сохранено на этом устройстве.",
    unsaved: "Сохранить не удалось. Не закрывайте приложение.", translating: "Перевод…", failed: "Не удалось перевести. Введите здесь.",
    locale: "ru-RU",
};

pub fn text(lang: &str) -> &'static Text {
    match lang { "hy" => &HY, "ru" => &RU, _ => &EN }
}
