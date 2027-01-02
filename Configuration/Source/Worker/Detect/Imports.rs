//! # Worker::Detect::Imports: the dependencies one worker names

/// The dependencies one worker names.
pub(crate) fn Fn(Path: &Path) -> Vec<String> {
	let Text = R!(Take_Ok_Or(
		Hosted::Scan::File::Text(Path),
		Text,
		_,
		return Vec::new()
	));

	let mut Dependencies = Vec::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		match Trimmed.starts_with("import ") {
			true => {
				match Trimmed.find("from") {
					Some(At) => {
						let Rest = &Trimmed[At + 4..];

						match Rest.find('"') {
							Some(Open) => {
								match Rest[Open + 1..].find('"') {
									Some(Close) => {
										Dependencies.push(
											Rest[Open + 1..Open + 1 + Close]
												.to_string(),
										);
									},

									None => {},
								}
							},

							None => {},
						}
					},

					None => {},
				}
			},

			false => {},
		}

		match Trimmed.starts_with("importScripts(") {
			true => {
				match Trimmed.find('(') {
					Some(Open) => {
						match Trimmed[Open + 1..].find(')') {
							Some(Close) => {
								for Each in Trimmed[Open + 1..Open + 1 + Close]
									.split(',')
								{
									let Each = Each
										.trim()
										.trim_matches('"')
										.trim_matches('\'');

									match Each.is_empty() {
										true => {},

										false => {
											Dependencies.push(Each.to_string());
										},
									}
								}
							},

							None => {},
						}
					},

					None => {},
				}
			},

			false => {},
		}
	}

	Dependencies
}

use std::path::{Path, PathBuf};

use rayon::prelude::*;
use walkdir::WalkDir;

use crate::{Configuration, Worker::Info};
