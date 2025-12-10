# \StudylistWordsApi

All URIs are relative to *https://api.frdic.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**api_open_v1_studylist_word_get**](StudylistWordsApi.md#api_open_v1_studylist_word_get) | **GET** /api/open/v1/studylist/word | Get a single word in studylist
[**api_open_v1_studylist_word_post**](StudylistWordsApi.md#api_open_v1_studylist_word_post) | **POST** /api/open/v1/studylist/word | Add a single word to a studylist
[**api_open_v1_studylist_words_delete**](StudylistWordsApi.md#api_open_v1_studylist_words_delete) | **DELETE** /api/open/v1/studylist/words | Remove words from a studylist (batch)
[**api_open_v1_studylist_words_get**](StudylistWordsApi.md#api_open_v1_studylist_words_get) | **GET** /api/open/v1/studylist/words | Get words in a studylist
[**api_open_v1_studylist_words_post**](StudylistWordsApi.md#api_open_v1_studylist_words_post) | **POST** /api/open/v1/studylist/words | Add words to a studylist (batch)



## api_open_v1_studylist_word_get

> models::StudylistWordDetail api_open_v1_studylist_word_get(language, word)
Get a single word in studylist

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**language** | **String** | Language (en/fr/de/es) | [required] |
**word** | **String** |  | [required] |

### Return type

[**models::StudylistWordDetail**](StudylistWordDetail.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## api_open_v1_studylist_word_post

> models::ApiOpenV1StudylistCategoryPatch201Response api_open_v1_studylist_word_post(studylist_word_create)
Add a single word to a studylist

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**studylist_word_create** | [**StudylistWordCreate**](StudylistWordCreate.md) |  | [required] |

### Return type

[**models::ApiOpenV1StudylistCategoryPatch201Response**](_api_open_v1_studylist_category_patch_201_response.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## api_open_v1_studylist_words_delete

> api_open_v1_studylist_words_delete(studylist_words_delete)
Remove words from a studylist (batch)

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**studylist_words_delete** | [**StudylistWordsDelete**](StudylistWordsDelete.md) |  | [required] |

### Return type

 (empty response body)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## api_open_v1_studylist_words_get

> models::ApiOpenV1StudylistWordsGet200Response api_open_v1_studylist_words_get(category_id, language, page, page_size)
Get words in a studylist

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**category_id** | **String** | Studylist ID | [required] |
**language** | **String** | Language (en/fr/de/es) | [required] |
**page** | Option<**i32**> | Page number (0-based) |  |[default to 0]
**page_size** | Option<**i32**> | Page size |  |[default to 100]

### Return type

[**models::ApiOpenV1StudylistWordsGet200Response**](_api_open_v1_studylist_words_get_200_response.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## api_open_v1_studylist_words_post

> models::ApiOpenV1StudylistCategoryPatch201Response api_open_v1_studylist_words_post(studylist_words_add)
Add words to a studylist (batch)

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**studylist_words_add** | [**StudylistWordsAdd**](StudylistWordsAdd.md) |  | [required] |

### Return type

[**models::ApiOpenV1StudylistCategoryPatch201Response**](_api_open_v1_studylist_category_patch_201_response.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

