# Hikana

**Hikana** is a simple Rust quiz program for learning Japanese basics:


It is designed for **beginners** who want a simple, fun, and fast way to **practice and test** their Japanese step by step. Perfect for anyone just starting out with the language.

---

## Modes

Hikana includes different **modes** to help you practice step by step:

* **Numbers Mode** → practice Japanese numbers (0–100).
* **Chars Mode** → test your knowledge of hiragana and katakana characters.
* **Sentences Mode** → learn and quiz basic greetings and everyday phrases.

---

## Features

* Beginner-friendly flashcard style
* only hiragana + katakana, no kanji
* **Short meanings** → example: `morning`, `thanks`, `waterplease`
* **Romaji without spaces** → example: `ohayougozaimasu`

---

## Example

```bash
$ cargo run
What is the romaji for: おはよう
> ohayou
Correct! (morning)
```

Another example with katakana:

```bash
What is the romaji for: テレビ
> terebi
Correct! (tv)
```

---

## Why the name?

**Hikana** = **Hi**ragana + **Kana** (Katakana).
It means learning both scripts step by step with simple quizzes.

---

## Install

Make sure you have [Rust](https://www.rust-lang.org/learn/get-started) installed on your system. Rust is a modern, fast, and safe programming language, and you’ll need it to build and run **Hikana**.

Clone the project and run:

```bash
git clone https://github.com/yourname/hikana.git
cd hikana
make install
```

