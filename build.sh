#!/bin/bash

echo "Задаем переменную окружения"
if [ -f .env ]; then
    export $(grep -v '^#' .env | xargs)
else 
    echo ".env файл не найден"
    exit 1
fi

echo "Запуск"
cargo run
status=$?

if [ $status -ne 0 ]; then
    echo "Ошибка при запуске: $status"
    exit $status
fi
