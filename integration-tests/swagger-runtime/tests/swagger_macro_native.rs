use nest_core::{Controller, Module, NestFactory, NestFactoryOptions};
use nestrs_swagger_macros::{ApiController, ApiDto};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use swagger::{DocumentBuilder, SwaggerDocumentOptions, SwaggerModule};

#[ApiDto]
#[derive(Serialize, Deserialize)]
struct WidgetDto {
    #[ApiProperty(description = "Widget name", example = "Test widget")]
    name: String,
    #[ApiPropertyOptional(required = true)]
    label: String,
}
#[derive(Default)]
struct WidgetsController;
#[ApiController("widgets")]
#[ApiTags("widgets-public")]
#[ApiNotFoundResponse(description = "Controller-level default")]
#[Controller("widgets")]
impl WidgetsController {
    #[Get(":id")]
    #[ApiOperation(summary = "Find widget")]
    #[ApiBearerAuth]
    #[ApiAcceptedResponse(description = "Accepted by macro")]
    #[ApiBadRequestResponse(description = "Invalid widget")]
    #[ApiQuery(name = "q", description = "search")]
    #[ApiQuery(name = "page", description = "page number")]
    fn find(&self, #[Param("id")] id: i32) -> nest_core::Json<Value> {
        nest_core::Json(json!({"id":id}))
    }
}
#[derive(Default)]
#[Module(controllers = [WidgetsController])]
struct Root;

#[tokio::test]
async fn native_and_manual_document_compare_macro_metadata() {
    let config = DocumentBuilder::new()
        .setTitle("Audit")
        .setVersion("1")
        .build();
    let manual = swagger::openapi::SwaggerScanner::new()
        .scanApplication([WidgetsController::swagger_controller()]);
    let app = NestFactory::createHttp(Root, NestFactoryOptions::default())
        .await
        .unwrap();
    let mut options = SwaggerDocumentOptions::default();
    options.addModel::<WidgetDto>();
    let native = SwaggerModule::createDocument(&app, config, Some(options))
        .await
        .unwrap();
    let m = &manual["paths"]["/widgets/{id}"]["get"];
    let n = &native["paths"]["/widgets/{id}"]["get"];
    let s = &native["components"]["schemas"]["WidgetDto"];
    assert_eq!(n["parameters"][0]["name"], "id");
    assert_eq!(s["properties"]["name"]["description"], "Widget name");
    assert_eq!(m["summary"], "Find widget");
    assert_eq!(m["security"], json!([{"bearer":[]}]));
    assert_eq!(m["responses"]["202"]["description"], "Accepted by macro");
    assert_eq!(n["summary"], m["summary"]);
    assert_eq!(n["security"], m["security"]);
    assert_eq!(n["tags"], m["tags"]);
    for status in ["202", "400", "404"] {
        assert_eq!(n["responses"][status], m["responses"][status]);
        assert!(!n["responses"][status].is_null());
    }
    for query in ["q", "page"] {
        assert!(
            n["parameters"]
                .as_array()
                .unwrap()
                .iter()
                .any(|p| p["name"] == query)
        );
    }
    assert_eq!(s["required"], json!(["name"]));
    assert_eq!(s["properties"]["label"]["type"], "string");
    app.close().await.unwrap();
}
