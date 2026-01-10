extends SceneTree

## Tests for Android Export Configuration
## Validates the export_presets.cfg file for Android platform

var failures: int = 0
var tests_run: int = 0


func _initialize() -> void:
	print("=== Starting Android Export Configuration Tests ===\n")
	
	# Test groups
	_test_export_presets_exists()
	_test_android_preset_configuration()
	_test_android_sdk_settings()
	_test_android_architecture_settings()
	_test_android_screen_settings()
	_test_android_package_settings()
	
	# Summary
	print("\n=== Test Summary ===")
	print("Tests run: %d" % tests_run)
	print("Failures: %d" % failures)
	
	if failures == 0:
		print("✅ All tests passed!")
		quit()
	else:
		push_error("❌ %d tests failed" % failures)
		quit(1)


func _test_export_presets_exists() -> void:
	print("--- Testing Export Presets File Exists ---")
	
	var export_presets_path := "res://export_presets.cfg"
	_assert(FileAccess.file_exists(export_presets_path),
		"export_presets.cfg should exist at project root")


func _test_android_preset_configuration() -> void:
	print("--- Testing Android Preset Configuration ---")
	
	var config := ConfigFile.new()
	var err := config.load("res://export_presets.cfg")
	
	_assert(err == OK,
		"export_presets.cfg should be loadable")
	
	if err != OK:
		return
	
	# Test preset exists
	_assert(config.has_section("preset.0"),
		"export_presets.cfg should have [preset.0] section")
	
	# Test basic preset properties
	_assert(config.get_value("preset.0", "name", "") == "Android",
		"Preset name should be 'Android'")
	
	_assert(config.get_value("preset.0", "platform", "") == "Android",
		"Platform should be 'Android'")
	
	_assert(config.get_value("preset.0", "runnable", false) == true,
		"Preset should be runnable")
	
	_assert(config.get_value("preset.0", "export_path", "") == "./exports/breakpoint.apk",
		"Export path should be './exports/breakpoint.apk'")


func _test_android_sdk_settings() -> void:
	print("--- Testing Android SDK Settings ---")
	
	var config := ConfigFile.new()
	var err := config.load("res://export_presets.cfg")
	
	if err != OK:
		return
	
	# Test SDK versions
	var min_sdk := config.get_value("preset.0.options", "gradle_build/min_sdk", 0)
	_assert(min_sdk == 21,
		"Minimum SDK should be 21 (Android 5.0 Lollipop)")
	
	var target_sdk := config.get_value("preset.0.options", "gradle_build/target_sdk", 0)
	_assert(target_sdk == 34,
		"Target SDK should be 34 (Android 14)")
	
	# Minimum SDK should be less than target SDK
	_assert(min_sdk < target_sdk,
		"Minimum SDK should be less than target SDK")
	
	# Gradle build should be enabled
	_assert(config.get_value("preset.0.options", "gradle_build/use_gradle_build", false) == true,
		"Gradle build should be enabled")


func _test_android_architecture_settings() -> void:
	print("--- Testing Android Architecture Settings ---")
	
	var config := ConfigFile.new()
	var err := config.load("res://export_presets.cfg")
	
	if err != OK:
		return
	
	# Test architectures
	_assert(config.get_value("preset.0.options", "architectures/arm64-v8a", false) == true,
		"ARM64-v8a architecture should be enabled")
	
	# 32-bit architectures should be disabled (Google Play requirement)
	_assert(config.get_value("preset.0.options", "architectures/armeabi-v7a", true) == false,
		"ARMv7 architecture should be disabled")
	
	_assert(config.get_value("preset.0.options", "architectures/x86", true) == false,
		"x86 architecture should be disabled")
	
	_assert(config.get_value("preset.0.options", "architectures/x86_64", true) == false,
		"x86_64 architecture should be disabled")


func _test_android_screen_settings() -> void:
	print("--- Testing Android Screen Settings ---")
	
	var config := ConfigFile.new()
	var err := config.load("res://export_presets.cfg")
	
	if err != OK:
		return
	
	# Test screen support for different sizes
	_assert(config.get_value("preset.0.options", "screen/support_small", false) == true,
		"Small screens should be supported")
	
	_assert(config.get_value("preset.0.options", "screen/support_normal", false) == true,
		"Normal screens should be supported")
	
	_assert(config.get_value("preset.0.options", "screen/support_large", false) == true,
		"Large screens should be supported")
	
	_assert(config.get_value("preset.0.options", "screen/support_xlarge", false) == true,
		"XLarge screens should be supported")
	
	# Test immersive mode for full-screen gaming
	_assert(config.get_value("preset.0.options", "screen/immersive_mode", false) == true,
		"Immersive mode should be enabled for full-screen experience")


func _test_android_package_settings() -> void:
	print("--- Testing Android Package Settings ---")
	
	var config := ConfigFile.new()
	var err := config.load("res://export_presets.cfg")
	
	if err != OK:
		return
	
	# Test package identifiers
	var package_name := config.get_value("preset.0.options", "package/unique_name", "")
	_assert(package_name == "com.batazor.breakpoint",
		"Package unique name should be 'com.batazor.breakpoint'")
	
	_assert(config.get_value("preset.0.options", "package/name", "") == "Breakpoint",
		"Package display name should be 'Breakpoint'")
	
	# Test version info
	_assert(config.get_value("preset.0.options", "version/code", 0) == 1,
		"Version code should be 1")
	
	_assert(config.get_value("preset.0.options", "version/name", "") == "1.0",
		"Version name should be '1.0'")
	
	# Test package name format (should follow reverse domain notation)
	_assert(package_name.begins_with("com."),
		"Package name should follow reverse domain notation (com.)")
	
	_assert(package_name.count(".") >= 2,
		"Package name should have at least 3 segments separated by dots")


func _assert(condition: bool, message: String) -> void:
	tests_run += 1
	if condition:
		print("  ✓ %s" % message)
	else:
		failures += 1
		print("  ✗ %s" % message)
