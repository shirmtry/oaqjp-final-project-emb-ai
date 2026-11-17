# Final project

## Emotion Detector

Emotion Detector is an AI-based web application that analyzes a piece of text and identifies the emotion it expresses using the Watson NLP library.

The application detects five emotions: anger, disgust, fear, joy and sadness, and reports the dominant emotion together with the score of every emotion.

## Project structure

```
emotion-detector/
├── EmotionDetection/
│   ├── __init__.py
│   └── emotion_detection.py
├── templates/
│   └── index.html
├── static/
│   └── mywebscript.js
├── server.py
└── test_emotion_detection.py
```

## How it works

- `emotion_detection.py` sends the input text to the Watson NLP `EmotionPredict` service and formats the response as a dictionary: `anger`, `disgust`, `fear`, `joy`, `sadness` and `dominant_emotion`.
- `EmotionDetection/__init__.py` exposes the module as a package.
- `test_emotion_detection.py` contains unit tests for all five emotions.
- `server.py` deploys the application with Flask and renders the web interface.
- Invalid or blank text is answered with the message `Invalid text! Please try again!`.

## Running the application

```bash
pip install flask requests
python server.py
```

Then open `http://localhost:5000` in a browser, enter a sentence and select **Run Sentiment Analysis**.

## Running the unit tests

```bash
python -m unittest test_emotion_detection.py
```
