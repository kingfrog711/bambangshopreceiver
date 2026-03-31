# BambangShop Receiver App
Tutorial and Example for Advanced Programming 2024 - Faculty of Computer Science, Universitas Indonesia

Name: Gunata Prajna Putra Sakri
NPM: 2406453461

---

## About this Project
In this repository, we have provided you a REST (REpresentational State Transfer) API project using Rocket web framework.

This project consists of four modules:
1.  `controller`: this module contains handler functions used to receive request and send responses.
    In Model-View-Controller (MVC) pattern, this is the Controller part.
2.  `model`: this module contains structs that serve as data containers.
    In MVC pattern, this is the Model part.
3.  `service`: this module contains structs with business logic methods.
    In MVC pattern, this is also the Model part.
4.  `repository`: this module contains structs that serve as databases.
    You can use methods of the struct to get list of objects, or operating an object (create, read, update, delete).

This repository provides a Rocket web framework skeleton that you can work with.

As this is an Observer Design Pattern tutorial repository, you need to implement a feature: `Notification`.
This feature will receive notifications of creation, promotion, and deletion of a product, when this receiver instance is subscribed to a certain product type.
The notification will be sent using HTTP POST request, so you need to make the receiver endpoint in this project.

## API Documentations

You can download the Postman Collection JSON here: https://ristek.link/AdvProgWeek7Postman

After you download the Postman Collection, you can try the endpoints inside "BambangShop Receiver" folder.

Postman is an installable client that you can use to test web endpoints using HTTP request.
You can also make automated functional testing scripts for REST API projects using this client.
You can install Postman via this website: https://www.postman.com/downloads/

## How to Run in Development Environment
1.  Set up environment variables first by creating `.env` file.
    Here is the example of `.env` file:
    ```bash
    ROCKET_PORT=8001
    APP_INSTANCE_ROOT_URL=http://localhost:${ROCKET_PORT}
    APP_PUBLISHER_ROOT_URL=http://localhost:8000
    APP_INSTANCE_NAME=Safira Sudrajat
    ```
    Here are the details of each environment variable:
    | variable                | type   | description                                                     |
    |-------------------------|--------|-----------------------------------------------------------------|
    | ROCKET_PORT             | string | Port number that will be listened by this receiver instance.    |
    | APP_INSTANCE_ROOT_URL   | string | URL address where this receiver instance can be accessed.       |
    | APP_PUUBLISHER_ROOT_URL | string | URL address where the publisher instance can be accessed.       |
    | APP_INSTANCE_NAME       | string | Name of this receiver instance, will be shown on notifications. |
2.  Use `cargo run` to run this app.
    (You might want to use `cargo check` if you only need to verify your work without running the app.)
3.  To simulate multiple instances of BambangShop Receiver (as the tutorial mandates you to do so),
    you can open new terminal, then edit `ROCKET_PORT` in `.env` file, then execute another `cargo run`.

    For example, if you want to run 3 (three) instances of BambangShop Receiver at port `8001`, `8002`, and `8003`, you can do these steps:
    -   Edit `ROCKET_PORT` in `.env` to `8001`, then execute `cargo run`.
    -   Open new terminal, edit `ROCKET_PORT` in `.env` to `8002`, then execute `cargo run`.
    -   Open another new terminal, edit `ROCKET_PORT` in `.env` to `8003`, then execute `cargo run`.

## Mandatory Checklists (Subscriber)
-   [ ] Clone https://gitlab.com/ichlaffterlalu/bambangshop-receiver to a new repository.
-   **STAGE 1: Implement models and repositories**
    -   [ ] Commit: `Create Notification model struct.`
    -   [ ] Commit: `Create SubscriberRequest model struct.`
    -   [ ] Commit: `Create Notification database and Notification repository struct skeleton.`
    -   [ ] Commit: `Implement add function in Notification repository.`
    -   [ ] Commit: `Implement list_all_as_string function in Notification repository.`
    -   [ ] Write answers of your learning module's "Reflection Subscriber-1" questions in this README.
-   **STAGE 3: Implement services and controllers**
    -   [ ] Commit: `Create Notification service struct skeleton.`
    -   [ ] Commit: `Implement subscribe function in Notification service.`
    -   [ ] Commit: `Implement subscribe function in Notification controller.`
    -   [ ] Commit: `Implement unsubscribe function in Notification service.`
    -   [ ] Commit: `Implement unsubscribe function in Notification controller.`
    -   [ ] Commit: `Implement receive_notification function in Notification service.`
    -   [ ] Commit: `Implement receive function in Notification controller.`
    -   [ ] Commit: `Implement list_messages function in Notification service.`
    -   [ ] Commit: `Implement list function in Notification controller.`
    -   [ ] Write answers of your learning module's "Reflection Subscriber-2" questions in this README.

## Your Reflections
This is the place for you to write reflections:

### Mandatory (Subscriber) Reflections

#### Reflection Subscriber-1

**1. Why do we use RwLock<> instead of Mutex<>?**

Both `RwLock` and `Mutex` give you thread-safe access to shared data, but they differ in how many threads can access simultaneously. `Mutex` is exclusive — only one thread can hold the lock at a time, even for reads. `RwLock` allows many concurrent readers but ensures exclusive access for writes.

For `NOTIFICATIONS: RwLock<Vec<Notification>>`, the most common operation is reading — every time someone hits `GET /`, `list_all_as_string()` calls `NOTIFICATIONS.read()`. With `Mutex`, those read requests would queue up behind each other even though there's no actual conflict between them. With `RwLock`, multiple `GET /` requests can run simultaneously. Only `POST /receive` needs a write lock via `NOTIFICATIONS.write()`. Using `Mutex` here would be unnecessarily restrictive and would hurt throughput for a read-heavy workload like this.

**2. Why can't Rust mutate a static variable the way Java can?**

In Java, you can just write `SomeClass.staticField = value` and the compiler won't stop you — but that can easily cause data races if two threads do it at the same time. Java leaves it to you to add `synchronized` or `volatile` if you care.

Rust takes a stricter approach: mutable global state is `unsafe` by default because the compiler can't statically guarantee no two threads will write to it simultaneously. That's why `lazy_static!` exists — it forces you to wrap mutable data in a thread-safe type (`RwLock`, `Mutex`, `DashMap`, etc.) so that the safety guarantee is encoded in the type system, not left as a runtime concern. In my `NotificationRepository`, I had to write `NOTIFICATIONS.write().unwrap()` explicitly to get mutable access, and Rust verifies that only one writer can hold that lock at a time. It's more verbose than Java, but it makes data races impossible at compile time rather than catching them (maybe) at runtime.

---

#### Reflection Subscriber-2

**1. Did you explore parts outside the tutorial steps, like src/lib.rs?**

Yes, I looked at `src/lib.rs` carefully since my service code depended on it. A few things I found interesting:

- `REQWEST_CLIENT` is a `lazy_static` singleton — one shared HTTP client across all requests. This is intentional; reusing a client is more efficient than creating a new one per request since it reuses connection pools.
- `APP_CONFIG` uses Figment to merge `Serialized::defaults(AppConfig::default())` with `Env::prefixed("APP_")`. This means any `.env` variable like `APP_PUBLISHER_ROOT_URL` automatically overrides the default. It's a clean pattern — the struct's `Default` impl acts as the fallback, and environment variables layer on top.
- The `Result<T>` type alias points to `Custom<Json<ErrorResponse>>`, so every service function that returns `Result` is actually returning a Rocket-compatible HTTP response with a proper status code and JSON body. This is why `compose_error_response()` works cleanly across all layers without extra boilerplate.

**2. How does Observer pattern help with adding more subscribers? What about multiple Main app instances?**

Adding a new receiver instance is effortless. I just run the same binary on a new port, adjust the `.env` file, and call `POST /subscribe/{product_type}` once. The publisher's `SUBSCRIBERS` DashMap picks it up immediately — no code changes, no restarts. This is exactly what the Observer pattern is supposed to do: subscribers can be added or removed dynamically without touching the publisher's internals. It's open for extension.

For multiple Main app instances, it gets harder. Each publisher instance has its own `SUBSCRIBERS` DashMap in memory. If a receiver subscribes to publisher-1, publisher-2 has no idea it exists. Any event on publisher-2 won't reach that receiver. To handle this properly, you'd need a shared external store (like Redis) for the subscriber list, or a message broker (like Kafka) to synchronize events across instances. The current in-process singleton design doesn't scale horizontally without that.

**3. Did you write tests or enhance the Postman collection?**

I used the provided Postman collection to manually test the full notification flow: subscribe a receiver to a product type, create/publish/delete a product on the publisher, then check `GET /` on the receiver to confirm the notification arrived. This end-to-end test confirmed the thread-based HTTP push from the publisher was working correctly.

I haven't written automated Rust unit tests yet for this module, but I can see it being useful — especially for the `NotificationRepository` functions, which are pure logic (add, list) and easy to test in isolation. For the group project, setting up automated Postman tests for the API contracts would help catch regressions early when multiple people are working on the same endpoints.
