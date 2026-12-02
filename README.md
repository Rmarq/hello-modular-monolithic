Project Description: Hello World
1. Project Overview
The objective of this project is to develop a simple web application using Rust, with the primary purpose of demonstrating how to implement a Modular Monolithic Architecture.

The application will be a configurable "Hello, World" application. Users will be able to select different greetings and worlds to dynamically customize the displayed message. They will also be able to create new greetings and worlds, which will be stored persistently and made available for future selection.

Although the application is deliberately simple, it should demonstrate fundamental architectural principles such as modularity, separation of concerns, high cohesion, low coupling and module independence.
2. Functional Requirements
The application must provide the following functionality:
- Display a greeting message, initially set to "Hello, World!".
- Allow users to select a greeting from a list of available greetings.
- Allow users to select a world from a list of available worlds.
- Dynamically update the displayed message whenever either selection changes.
- Allow users to create new greetings.
- Allow users to create new worlds.
- Persist newly created greetings and worlds in a database.
- Make newly created entries immediately available for selection.
- Preserve created entries between application restarts.
3. Architectural Requirements
The application must follow a Modular Monolithic Architecture.

It will consist of a single application, running as a single server and deployed as a single unit.

The application will contain two independent business modules:
- Greeting: Responsible for managing greetings.
- World: Responsible for managing worlds.
Module independence is a fundamental requirement. Each module must own its business logic, domain and data, and expose clearly defined interfaces.

Neither module should depend on or access the internal implementation of the other. Both modules should be independently understandable and potentially extractable into separate services in the future.

The application must also provide the following capabilities:
- Serve the frontend application.
- Expose REST APIs for interacting with the business modules.
- Coordinate the execution of the different modules.
The modules will share the application's runtime and infrastructure without compromising their independence.
4. Technology Requirements
The application will be developed using the following technologies:
Concern	Technology
Programming language	Rust
Web framework	Axum
Asynchronous runtime	Tokio
Database	SQLite
Database access	SQLx
Serialization	Serde
Frontend	HTML, CSS and Vanilla JavaScript


The application should remain lightweight and avoid unnecessary dependencies or infrastructure.
5. Scope and Non-Goals
The project is intended as an educational reference implementation, not a production-ready application.

The following are explicitly outside its scope:
- Microservices or distributed architecture.
- Authentication and user management.
- Docker and Kubernetes.
- Event-driven architecture or message brokers.
- CQRS.
- Complex frontend frameworks.
- Multiple independently deployed applications.
6. Main Objective
The ultimate goal is to deliver a small, functional and understandable Rust web application that demonstrates the fundamental principles of Modular Monolithic Architecture, particularly the independence of business modules within a single deployable application.

The implementation should prioritize architectural clarity and simplicity over feature richness or technical complexity.