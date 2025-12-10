# \StudylistNotesApi

All URIs are relative to *https://api.frdic.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**api_open_v1_studylist_note_delete**](StudylistNotesApi.md#api_open_v1_studylist_note_delete) | **DELETE** /api/open/v1/studylist/note | Delete a note for a word
[**api_open_v1_studylist_note_get**](StudylistNotesApi.md#api_open_v1_studylist_note_get) | **GET** /api/open/v1/studylist/note | Get a note for a word
[**api_open_v1_studylist_note_post**](StudylistNotesApi.md#api_open_v1_studylist_note_post) | **POST** /api/open/v1/studylist/note | Create a note for a word
[**api_open_v1_studylist_notes_get**](StudylistNotesApi.md#api_open_v1_studylist_notes_get) | **GET** /api/open/v1/studylist/notes | List all notes



## api_open_v1_studylist_note_delete

> models::ApiOpenV1StudylistCategoryPatch201Response api_open_v1_studylist_note_delete(studylist_note_delete)
Delete a note for a word

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**studylist_note_delete** | [**StudylistNoteDelete**](StudylistNoteDelete.md) |  | [required] |

### Return type

[**models::ApiOpenV1StudylistCategoryPatch201Response**](_api_open_v1_studylist_category_patch_201_response.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## api_open_v1_studylist_note_get

> models::ApiOpenV1StudylistNoteGet200Response api_open_v1_studylist_note_get(language, word)
Get a note for a word

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**language** | **String** | Language (en/fr/de/es) | [required] |
**word** | **String** | Word to fetch note for | [required] |

### Return type

[**models::ApiOpenV1StudylistNoteGet200Response**](_api_open_v1_studylist_note_get_200_response.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## api_open_v1_studylist_note_post

> models::ApiOpenV1StudylistCategoryPatch201Response api_open_v1_studylist_note_post(studylist_note_create)
Create a note for a word

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**studylist_note_create** | [**StudylistNoteCreate**](StudylistNoteCreate.md) |  | [required] |

### Return type

[**models::ApiOpenV1StudylistCategoryPatch201Response**](_api_open_v1_studylist_category_patch_201_response.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## api_open_v1_studylist_notes_get

> models::ApiOpenV1StudylistNotesGet200Response api_open_v1_studylist_notes_get(language, page, page_size)
List all notes

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**language** | **String** | Language (en/fr/de/es) | [required] |
**page** | Option<**i32**> | Page number (0-based) |  |[default to 0]
**page_size** | Option<**i32**> | Page size |  |[default to 100]

### Return type

[**models::ApiOpenV1StudylistNotesGet200Response**](_api_open_v1_studylist_notes_get_200_response.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

