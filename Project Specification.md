Project Specification: Hello World – A Modular Monolithic Web Application
1. Project Overview
The objective of this project is to build a simple web application using Rust, with the primary goal of demonstrating how to implement a Modular Monolithic Architecture.

The application itself will be a configurable "Hello, World" application. Users will be able to select different greetings and different worlds, dynamically changing the displayed message. They will also be able to create new greetings and worlds, which will be persisted in a database and made available for future selection.

Although the application is deliberately simple, its architecture should demonstrate good software engineering practices, particularly:
- Separation of concerns.
- High cohesion and low coupling.
- Domain isolation.
- Clear module boundaries.
- Independent module development.
- Shared infrastructure.
- Explicit module interfaces.
The application will consist of a single Rust application, running as a single server and deployed as a single unit, containing two independent business modules: Greeting and World.

The project is intended primarily as an educational reference implementation rather than a production-ready application.
2. Functional Requirements
2.1. Initial application screen
When accessing the application for the first time, the user should see:
- A dynamically generated greeting message, initially displaying "Hello, World!".
- A selection form for choosing a greeting.
- A selection form for choosing a world.
- A form for creating a new greeting.
- A form for creating a new world.
Conceptually, the interface should look like this:
              Hello, World!

        ┌────────────────────────┐
        │ Select a Greeting    ▼ │
        └────────────────────────┘

        ┌────────────────────────┐
        │ Select a World       ▼ │
        └────────────────────────┘

        ┌────────────────────────┐
        │ Create a Greeting      │
        │ [                    ] │
        │ [ Create ]             │
        └────────────────────────┘

        ┌────────────────────────┐
        │ Create a World         │
        │ [                    ] │
        │ [ Create ]             │
        └────────────────────────┘

The selection forms must be populated dynamically using data retrieved from the backend.
2.2. Selecting a greeting or a world
The user must be able to independently select a greeting and a world.

Whenever either selection changes, the displayed message must update accordingly.

For example:
Selected greeting	Selected world	Displayed message
Hello	World	Hello, World!
Good morning	World	Good morning, World!
Hello	Universe	Hello, Universe!
Welcome to	Rust	Welcome to, Rust!


The displayed message is constructed by combining the currently selected greeting and world.

There is no need to persist the selection itself. It is sufficient to maintain the current selection in the frontend.
2.3. Creating a greeting
The user must be able to create a new greeting by entering its text in the corresponding form.

When submitted:
1. The frontend sends a REST API request to the Greeting module.
2. The Greeting module validates the input.
3. The new greeting is persisted in the database.
4. The API returns the created greeting.
5. The frontend refreshes its greeting selection list.
6. The newly created greeting becomes available for selection.
The new greeting must remain available after restarting the application.
2.4. Creating a world
The user must be able to create a new world by entering its text in the corresponding form.

The workflow is equivalent to creating a greeting:
1. The frontend sends a REST API request to the World module.
2. The World module validates the input.
3. The new world is persisted in the database.
4. The API returns the created world.
5. The frontend refreshes its world selection list.
6. The newly created world becomes available for selection.
The new world must remain available after restarting the application.
3. Architectural Requirements
3.1. Overall architecture
The application must follow a Modular Monolithic Architecture.

It will consist of:
- One Rust application.
- One HTTP server.
- One deployable executable.
- One database.
- Two independent business modules.
- One frontend application.
The HTTP server will have two responsibilities:
1. Serve the frontend application (HTML, CSS and JavaScript).
2. Expose REST API endpoints and delegate requests to the appropriate business modules.
The architecture must not introduce microservices or require separate deployments for individual modules.
3.2. Business modules
The application must contain exactly two business modules.
Greeting module
Responsible for managing greetings.
- Creating greetings.
- Retrieving greetings.
- Validating greeting data.
- Persisting greeting data.
- Exposing its REST API.
World module
Responsible for managing worlds.
- Creating worlds.
- Retrieving worlds.
- Validating world data.
- Persisting world data.
- Exposing its REST API.
3.3. Module independence
Module independence is a fundamental architectural requirement of this project.

Each module must be designed as an independent business component, with clear ownership of its domain and internal implementation.

In particular:
- Each module owns its domain models.
- Each module owns its business rules.
- Each module owns its application services and use cases.
- Each module owns its persistence logic.
- Each module owns its database tables.
- Each module exposes a clearly defined interface to the rest of the application.
The Greeting module must not directly access the World module's internal implementation or database tables.

Likewise, the World module must not directly access the Greeting module's internal implementation or database tables.

Modules must interact with the rest of the application exclusively through their explicitly exposed interfaces.

For this application, there is no requirement for direct communication between the two business modules.

The goal is to ensure that each module could potentially be extracted into an independent microservice in the future, without having to rewrite its entire business logic.

This does not mean that the application needs to be designed for microservices from the beginning. It simply means that module boundaries must be respected.
3.4. Internal module structure
Each business module should follow a consistent internal organization inspired by Clean Architecture and Domain-Driven Design.

Each module should contain four main components:
Component	Responsibility
API	Exposes REST endpoints and handles HTTP requests and responses.
Application	Implements use cases and coordinates business operations.
Domain	Contains domain entities, rules and business logic.
Repository	Handles persistence and database operations.


The dependency direction should be kept explicit: the domain must not depend on the database, HTTP framework or other infrastructure technologies.

The repository implementation can depend on the database infrastructure, while the application layer uses an appropriate repository interface.
4. Database Architecture
The application will use a single SQLite database.

There will be two separate database tables:
Table	Owner	Example fields
greetings	Greeting module	id, text
worlds	World module	id, text


Each module is responsible for its own database schema, queries and migrations.

The database connection pool will be shared through the application's infrastructure layer.

However, sharing the database connection must not imply sharing ownership of database tables or SQL queries.

The application must use persistent storage so that created greetings and worlds remain available after restarting the server.
5. Frontend Architecture
The frontend should deliberately remain simple.

It will use:
- HTML for structure.
- CSS for presentation.
- Vanilla JavaScript for interactions and REST API communication.
No frontend framework is required.

The frontend must be served directly by the Rust application, using the same HTTP server that exposes the REST API.

The frontend must not contain business logic belonging to the Greeting or World modules.

Its responsibilities are limited to:
- Displaying the current greeting message.
- Loading available greetings and worlds.
- Handling user selections.
- Sending creation requests.
- Updating the interface based on API responses.
6. REST API Specification
Each module must expose its own REST API.

The initial API scope should remain deliberately small.
HTTP method	Endpoint	Module	Description
GET	/api/greetings	Greeting	Retrieve all greetings.
POST	/api/greetings	Greeting	Create a greeting.
GET	/api/worlds	World	Retrieve all worlds.
POST	/api/worlds	World	Create a world.


The REST API must use JSON for request and response payloads.

For example, creating a greeting:

Request:
POST /api/greetings
Content-Type: application/json

{
  "text": "Good morning"
}

Response:
{
  "id": 3,
  "text": "Good morning"
}

Each module must handle its own request validation and return appropriate HTTP status codes and error responses.
7. Technology Stack
The following technologies are recommended:
Concern	Technology
Programming language	Rust
HTTP server / REST API	Axum
Asynchronous runtime	Tokio
Database	SQLite
Database access	SQLx
Serialization	Serde
Frontend	HTML, CSS, Vanilla JavaScript


The application should be implemented as a single Cargo package, without introducing a multi-crate workspace at this stage.
8. Proposed Project Structure
The project should follow a structure similar to the following:
hello-world/
│
├── Cargo.toml
├── Cargo.lock
│
├── migrations/
│   ├── 001_create_greetings.sql
│   └── 002_create_worlds.sql
│
├── static/
│   ├── index.html
│   ├── style.css
│   └── app.js
│
└── src/
    │
    ├── main.rs
    ├── application.rs
    │
    ├── infrastructure/
    │   ├── mod.rs
    │   └── database.rs
    │
    └── modules/
        ├── mod.rs
        │
        ├── greeting/
        │   ├── mod.rs
        │   ├── api.rs
        │   ├── application.rs
        │   ├── domain.rs
        │   └── repository.rs
        │
        └── world/
            ├── mod.rs
            ├── api.rs
            ├── application.rs
            ├── domain.rs
            └── repository.rs

This structure is a starting point. The implementation may evolve slightly as long as the architectural principles and module boundaries are respected.
9. Explicit Non-Goals
To keep the project focused on its educational purpose, the following features are explicitly outside its scope:
- Microservices.
- Distributed architecture.
- Docker or Kubernetes.
- Authentication and authorization.
- User management.
- Event-driven architecture.
- Message brokers or event buses.
- CQRS.
- Complex dependency injection frameworks.
- Frontend frameworks.
- Multiple databases.
- Multiple independently deployed Cargo crates.
The objective is to demonstrate modularity without introducing unnecessary infrastructure or complexity.
10. Implementation and Learning Objectives
The application should be developed incrementally, with each step introducing a specific architectural concept.

The recommended implementation order is:
Step	Objective
1	Initialize the Rust project and configure dependencies.
2	Create the Axum server and serve the static frontend.
3	Configure SQLite and database migrations.
4	Implement the Greeting module independently.
5	Implement the World module independently.
6	Integrate both modules into the main application.
7	Connect the frontend to the REST APIs.
8	Test persistence, module isolation and application behavior.


Throughout implementation, explanations should emphasize not only how to write the Rust code, but also why each architectural decision is made and which modular monolithic principle it demonstrates.
11. Definition of Success
The project will be considered successful when all the following conditions are met:
- [ ] The application runs as a single Rust executable.
- [ ] A single HTTP server serves both the frontend and REST APIs.
- [ ] The frontend displays "Hello, World!" by default.
- [ ] Greetings can be selected independently.
- [ ] Worlds can be selected independently.
- [ ] The displayed message updates when either selection changes.
- [ ] New greetings can be created and persisted.
- [ ] New worlds can be created and persisted.
- [ ] Newly created entries become immediately available for selection.
- [ ] Data survives application restarts.
- [ ] The Greeting module does not access the World module's internals.
- [ ] The World module does not access the Greeting module's internals.
- [ ] Both modules follow the same internal architectural conventions.
- [ ] Shared infrastructure does not compromise module independence.
The ultimate objective is to produce a small, understandable and working Rust application that serves as a practical reference for implementing a Modular Monolithic Architecture.