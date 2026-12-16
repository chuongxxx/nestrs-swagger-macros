# NestRS Swagger macros

Use the `ApiController` and `ApiDto` re-exports from `nestrs-swagger`.
The existing macro expansion expects that dependency to be available under
the crate name `swagger`.

- Put `#[ApiController]` **above** the native `#[Controller]` attribute: the
  Swagger macro translates decorators to Core metadata before Core consumes
  controller methods. The manual `swagger_controller()` scanner remains
  supported. Native docs can differ in inferred parameters or defaults.
- `#[ApiDto]` translates `#[ApiProperty(description = "...")]` to Rust docs
  for Utoipa. `#[ApiPropertyOptional]` marks a schema field optional, not
  nullable. Specify `nullable = true` separately when wanted; Rust's
  `Option<T>` can independently affect Utoipa nullability.
- These decorators describe the document. In particular, an advertised
  response status still needs native `#[HttpCode(...)]` or actual runtime
  response handling if it also changes the HTTP behavior.

### Integration test

Run `cargo test --manifest-path integration-tests/swagger-runtime/Cargo.toml`
to compare the source macro against the released native Swagger runtime. The
fixture deliberately pins Swagger 0.2.3, so it can run before any new runtime
release and does not change this macro crate's published dependency graph.
