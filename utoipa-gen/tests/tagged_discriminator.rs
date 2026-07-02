use utoipa::ToSchema;
use serde::{Serialize, Deserialize};

#[test]
#[cfg(feature = "tagged_discriminator")]
fn derive_enum_tagged_discriminator() {

    #[derive(ToSchema, Serialize, Deserialize)]
    struct OperationStatePending {
        id: String,
    }

    #[derive(ToSchema, Serialize, Deserialize)]
    struct OperationStateCompleted {
        result: String,
    }

    #[derive(ToSchema, Serialize, Deserialize)]
    #[serde(tag = "type")]
    enum OperationState {
        #[serde(rename = "pending")]
        Pending(OperationStatePending),
        #[serde(rename = "completed")]
        Completed(OperationStateCompleted),
    }

    let schema = <OperationState as utoipa::PartialSchema>::schema();
    let value = serde_json::to_value(schema).unwrap();

    let expected = serde_json::json!({
      "discriminator": {
        "mapping": {
          "completed": "#/components/schemas/OperationStateCompleted",
          "pending": "#/components/schemas/OperationStatePending"
        },
        "propertyName": "type"
      },
      "oneOf": [
        {
          "$ref": "#/components/schemas/OperationStatePending"
        },
        {
          "$ref": "#/components/schemas/OperationStateCompleted"
        }
      ]
    });

    assert_eq!(value, expected);
}

#[test]
#[cfg(feature = "tagged_discriminator")]
fn derive_enum_tagged_discriminator_complex() {
    #[derive(ToSchema, Serialize, Deserialize)]
    struct Item {
        name: String,
    }

    #[derive(ToSchema, Serialize, Deserialize)]
    #[serde(tag = "kind", rename_all = "camelCase")]
    enum ComplexEnum {
        #[serde(rename = "renamed_variant")]
        VariantRef(Item),
        
        InlineVariant {
            value: i32
        }
    }
    
    let schema = <ComplexEnum as utoipa::PartialSchema>::schema();
    let value = serde_json::to_value(schema).unwrap();

    // Ref variants are bare refs in oneOf, mapped to the referenced schema.
    // Struct variants are synthesized into a named `{Enum}{Variant}` component
    // (tag property included) and mapped as well.

    let expected = serde_json::json!({
      "discriminator": {
        "mapping": {
          "inlineVariant": "#/components/schemas/ComplexEnumInlineVariant",
          "renamed_variant": "#/components/schemas/Item"
        },
        "propertyName": "kind"
      },
      "oneOf": [
        {
          "$ref": "#/components/schemas/Item"
        },
        {
          "$ref": "#/components/schemas/ComplexEnumInlineVariant"
        }
      ]
    });

    assert_eq!(value, expected);

    // The synthesized component must be registered via `schemas()` and carry
    // the discriminator tag property.
    let mut schemas = Vec::new();
    <ComplexEnum as utoipa::ToSchema>::schemas(&mut schemas);
    let (_, synthesized) = schemas
        .iter()
        .find(|(name, _)| name == "ComplexEnumInlineVariant")
        .expect("synthesized variant component must be registered");
    let synthesized = serde_json::to_value(synthesized).unwrap();

    let expected_component = serde_json::json!({
      "type": "object",
      "required": [
        "value",
        "kind"
      ],
      "properties": {
        "kind": {
          "type": "string",
          "enum": [
            "inlineVariant"
          ]
        },
        "value": {
          "type": "integer",
          "format": "int32"
        }
      }
    });

    assert_eq!(synthesized, expected_component);
}

#[test]
#[cfg(feature = "tagged_discriminator")]
fn derive_enum_tagged_discriminator_struct_variants() {
    #[derive(ToSchema, Serialize, Deserialize)]
    struct PersonalBody {
        tc_id_number: String,
        name: String,
    }

    #[derive(ToSchema, Serialize, Deserialize)]
    struct EnterpriseBody {
        tax_plate: String,
    }

    #[derive(ToSchema, Serialize, Deserialize)]
    #[serde(tag = "kind", rename_all = "lowercase")]
    enum SignupBody {
        Personal { personal: PersonalBody },
        Enterprise { enterprise: EnterpriseBody },
    }

    let schema = <SignupBody as utoipa::PartialSchema>::schema();
    let value = serde_json::to_value(schema).unwrap();

    let expected = serde_json::json!({
      "discriminator": {
        "mapping": {
          "enterprise": "#/components/schemas/SignupBodyEnterprise",
          "personal": "#/components/schemas/SignupBodyPersonal"
        },
        "propertyName": "kind"
      },
      "oneOf": [
        {
          "$ref": "#/components/schemas/SignupBodyPersonal"
        },
        {
          "$ref": "#/components/schemas/SignupBodyEnterprise"
        }
      ]
    });

    assert_eq!(value, expected);

    // Synthesized components registered, tag included, and field refs
    // (PersonalBody / EnterpriseBody) still collected.
    let mut schemas = Vec::new();
    <SignupBody as utoipa::ToSchema>::schemas(&mut schemas);
    let names = schemas.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>();
    assert!(names.contains(&"SignupBodyPersonal"), "got: {names:?}");
    assert!(names.contains(&"SignupBodyEnterprise"), "got: {names:?}");
    assert!(names.contains(&"PersonalBody"), "got: {names:?}");
    assert!(names.contains(&"EnterpriseBody"), "got: {names:?}");

    let (_, personal) = schemas
        .iter()
        .find(|(name, _)| name == "SignupBodyPersonal")
        .unwrap();
    let personal = serde_json::to_value(personal).unwrap();
    assert_eq!(
        personal["required"],
        serde_json::json!(["personal", "kind"])
    );
    assert_eq!(
        personal["properties"]["kind"]["enum"],
        serde_json::json!(["personal"])
    );
    assert_eq!(
        personal["properties"]["personal"]["$ref"],
        serde_json::json!("#/components/schemas/PersonalBody")
    );
}

#[test]
#[cfg(feature = "tagged_discriminator")]
fn derive_enum_tagged_discriminator_generic_enum_falls_back_inline() {
    #[derive(ToSchema, Serialize, Deserialize)]
    #[serde(tag = "kind")]
    enum GenericBody<T: utoipa::ToSchema> {
        Wrapped { value: T },
    }

    let schema = <GenericBody<String> as utoipa::PartialSchema>::schema();
    let value = serde_json::to_value(schema).unwrap();

    // Generic enums cannot get a single literal component name per variant —
    // they keep the pre-feature inline shape and no discriminator.
    assert!(value.get("discriminator").is_none(), "got: {value}");
    assert!(
        value["oneOf"][0].get("$ref").is_none(),
        "got: {value}"
    );
}
