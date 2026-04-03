use bevy::prelude::*;
use bevy_kira_audio::{
    AudioSource as KiraAudioSource,
    prelude::{Audio, AudioApp, AudioChannel, AudioControl},
};
use game_types::GameBalance;

use crate::asset_loading::AppState;

#[derive(Resource, Clone)]
pub struct GameplayAudioAssets {
    pub coins: [Handle<KiraAudioSource>; 2],
    pub punch_medium: [Handle<KiraAudioSource>; 5],
    pub plank_medium: [Handle<KiraAudioSource>; 5],
    pub mining: [Handle<KiraAudioSource>; 5],
    pub wood_light: [Handle<KiraAudioSource>; 5],
    pub wood_medium: [Handle<KiraAudioSource>; 5],
    pub wood_heavy: [Handle<KiraAudioSource>; 5],
}

#[derive(Resource, Clone)]
pub struct MusicAudioAssets {
    pub playlist: Vec<Handle<KiraAudioSource>>,
}

#[derive(Resource, Default)]
pub struct MusicChannel;

#[derive(Resource, Default)]
struct MusicPlaylistCursor {
    next_index: usize,
}

#[derive(Message, Clone, Copy, Debug)]
pub enum GameplayAudioEvent {
    Coins,
    PunchHit,
    WoodHit,
    ConstructionTick,
    ResourceMine,
    ResourceChop,
    BuildingCollapse,
}

pub struct GameAudioPlugin;

impl Plugin for GameAudioPlugin {
    fn build(&self, app: &mut App) {
        app.add_audio_channel::<MusicChannel>()
            .init_resource::<MusicPlaylistCursor>()
            .add_message::<GameplayAudioEvent>()
            .add_systems(
                Update,
                play_gameplay_audio.run_if(in_state(AppState::Playing)),
            )
            .add_systems(
                OnEnter(AppState::MainMenu),
                start_menu_music,
            )
            .add_systems(OnEnter(AppState::DevScenarioMenu), start_menu_music)
            .add_systems(OnEnter(AppState::UiKitTest), start_menu_music)
            .add_systems(
                OnEnter(AppState::Playing),
                (stop_music, start_gameplay_music).chain(),
            )
            .add_systems(OnExit(AppState::Playing), stop_music);
    }
}

fn start_menu_music(
    balance: Res<GameBalance>,
    music: Res<AudioChannel<MusicChannel>>,
    tracks: Res<MusicAudioAssets>,
    mut cursor: ResMut<MusicPlaylistCursor>,
) {
    music.stop();
    let track = next_music_track(&tracks, &mut cursor);
    music
        .play(track)
        .looped()
        .with_volume(balance.music.menu_volume_db);
}

fn start_gameplay_music(
    balance: Res<GameBalance>,
    music: Res<AudioChannel<MusicChannel>>,
    tracks: Res<MusicAudioAssets>,
    mut cursor: ResMut<MusicPlaylistCursor>,
) {
    music.stop();
    let track = next_music_track(&tracks, &mut cursor);
    music
        .play(track)
        .looped()
        .with_volume(balance.music.gameplay_volume_db);
}

fn stop_music(music: Res<AudioChannel<MusicChannel>>) {
    music.stop();
}

fn next_music_track(
    tracks: &MusicAudioAssets,
    cursor: &mut MusicPlaylistCursor,
) -> Handle<KiraAudioSource> {
    let len = tracks.playlist.len();
    assert!(len > 0, "music playlist must contain at least one track");
    let handle = tracks
        .playlist
        .get(cursor.next_index % len)
        .cloned()
        .unwrap_or_else(|| tracks.playlist[0].clone());
    cursor.next_index = (cursor.next_index + 1) % len;
    handle
}

fn play_gameplay_audio(
    audio: Res<Audio>,
    sounds: Res<GameplayAudioAssets>,
    mut events: MessageReader<GameplayAudioEvent>,
    mut cursor: Local<usize>,
) {
    for event in events.read() {
        let (handles, volume) = match event {
            GameplayAudioEvent::Coins => (&sounds.coins[..], -13.0),
            GameplayAudioEvent::PunchHit => (&sounds.punch_medium[..], -12.5),
            GameplayAudioEvent::WoodHit => (&sounds.wood_medium[..], -11.0),
            GameplayAudioEvent::ConstructionTick => (&sounds.plank_medium[..], -16.0),
            GameplayAudioEvent::ResourceMine => (&sounds.mining[..], -12.0),
            GameplayAudioEvent::ResourceChop => (&sounds.wood_light[..], -12.0),
            GameplayAudioEvent::BuildingCollapse => (&sounds.wood_heavy[..], -8.5),
        };

        let handle = handles[*cursor % handles.len()].clone();
        *cursor = cursor.wrapping_add(1);
        audio.play(handle).with_volume(volume);
    }
}
