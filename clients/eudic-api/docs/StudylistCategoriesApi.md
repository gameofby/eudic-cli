# \StudylistCategoriesApi

All URIs are relative to *https://api.frdic.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**api_open_v1_studylist_category_delete**](StudylistCategoriesApi.md#api_open_v1_studylist_category_delete) | **DELETE** /api/open/v1/studylist/category | Delete a studylist
[**api_open_v1_studylist_category_get**](StudylistCategoriesApi.md#api_open_v1_studylist_category_get) | **GET** /api/open/v1/studylist/category | List all studylists
[**api_open_v1_studylist_category_patch**](StudylistCategoriesApi.md#api_open_v1_studylist_category_patch) | **PATCH** /api/open/v1/studylist/category | Rename a studylist
[**api_open_v1_studylist_category_post**](StudylistCategoriesApi.md#api_open_v1_studylist_category_post) | **POST** /api/open/v1/studylist/category | Create a new studylist



## api_open_v1_studylist_category_delete

> api_open_v1_studylist_category_delete(studylist_category_delete)
Delete a studylist

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**studylist_category_delete** | [**StudylistCategoryDelete**](StudylistCategoryDelete.md) |  | [required] |

### Return type

 (empty response body)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## api_open_v1_studylist_category_get

> models::ApiOpenV1StudylistCategoryGet200Response api_open_v1_studylist_category_get(language)
List all studylists

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**language** | **String** | Language (en/fr/de/es) | [required] |

### Return type

[**models::ApiOpenV1StudylistCategoryGet200Response**](_api_open_v1_studylist_category_get_200_response.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## api_open_v1_studylist_category_patch

> models::ApiOpenV1StudylistCategoryPatch201Response api_open_v1_studylist_category_patch(studylist_category_update)
Rename a studylist

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**studylist_category_update** | [**StudylistCategoryUpdate**](StudylistCategoryUpdate.md) |  | [required] |

### Return type

[**models::ApiOpenV1StudylistCategoryPatch201Response**](_api_open_v1_studylist_category_patch_201_response.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## api_open_v1_studylist_category_post

> models::ApiOpenV1StudylistCategoryPost201Response api_open_v1_studylist_category_post(studylist_category_create)
Create a new studylist

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**studylist_category_create** | [**StudylistCategoryCreate**](StudylistCategoryCreate.md) |  | [required] |

### Return type

[**models::ApiOpenV1StudylistCategoryPost201Response**](_api_open_v1_studylist_category_post_201_response.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

